use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use jav_core::files::read_films;
use jav_core::{crawl, load_gallery, CrawlOptions, CrawlSort, EngineEvent};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

struct MockServer {
    base_url: String,
    handle: tokio::task::JoinHandle<()>,
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

async fn start_mock_server<F>(handler: F) -> MockServer
where
    F: Fn(&str, &str) -> (u16, &'static str, Vec<u8>) + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let handler = Arc::new(handler);
    let handle = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let handler = handler.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let Ok(n) = stream.read(&mut buf).await else {
                    return;
                };
                if n == 0 {
                    return;
                }
                let raw = String::from_utf8_lossy(&buf[..n]);
                let path = raw
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let (status, content_type, body) = handler(path, &raw);
                let reason = match status {
                    200 => "OK",
                    404 => "Not Found",
                    429 => "Too Many Requests",
                    503 => "Service Unavailable",
                    _ => "Error",
                };
                let head = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(&body).await;
                let _ = stream.shutdown().await;
            });
        }
    });
    MockServer {
        base_url: format!("http://{addr}"),
        handle,
    }
}

fn fixture_routes() -> HashMap<&'static str, Vec<u8>> {
    let mut map = HashMap::new();
    map.insert(
        "/",
        br#"<html><body>
            <a class="movie-box" href="/ABC-101">one</a>
            <a class="movie-box" href="/ABC-102">two</a>
        </body></html>"#
            .to_vec(),
    );
    map.insert(
        "/page/2",
        br#"<html><body>
            <a class="movie-box" href="/ABC-103">three</a>
        </body></html>"#
            .to_vec(),
    );
    map.insert("/page/3", br#"<html><body></body></html>"#.to_vec());
    map.insert(
        "/search/sakura",
        br#"<html><body>
            <a class="movie-box" href="/ABC-101">one</a>
        </body></html>"#
            .to_vec(),
    );
    map.insert("/search/sakura/2", br#"<html><body></body></html>"#.to_vec());
    map.insert(
        "/ABC-101",
        br#"<html><body>
            <h3>ABC-101 First Film</h3>
            <script>var a = 1;</script>
            <script>var b = 2;</script>
            <script>var gid = 101; var uc = 1; var img = '/pics/abc101.jpg';</script>
            <span class="genre"><label><a href="/genre/1">Drama</a></label></span>
            <div class="star-name"><a href="/star/1">Actor A</a></div>
        </body></html>"#
            .to_vec(),
    );
    map.insert(
        "/ABC-102",
        br#"<html><body>
            <h3>ABC-102 No Magnet Film</h3>
            <script>var a = 1;</script>
            <script>var b = 2;</script>
            <script>var gid = 102; var uc = 1; var img = '/pics/abc102.jpg';</script>
            <span class="genre"><label><a href="/genre/2">Action</a></label></span>
            <div class="star-name"><a href="/star/2">Actor B</a></div>
        </body></html>"#
            .to_vec(),
    );
    map.insert(
        "/ABC-103",
        br#"<html><body>
            <h3>ABC-103 Third Film</h3>
            <script>var a = 1;</script>
            <script>var b = 2;</script>
            <script>var gid = 103; var uc = 1; var img = '/pics/abc103.jpg';</script>
            <span class="genre"><label><a href="/genre/3">Classic</a></label></span>
            <div class="star-name"><a href="/star/3">Actor C</a></div>
        </body></html>"#
            .to_vec(),
    );
    map.insert("/pics/abc101.jpg", b"FAKEJPG101".to_vec());
    map.insert("/pics/abc102.jpg", b"FAKEJPG102".to_vec());
    map.insert("/pics/abc103.jpg", b"FAKEJPG103".to_vec());
    map
}

fn mock_ajax(path: &str) -> Vec<u8> {
    if path.contains("gid=101") {
        br#"<tr><td><a href="magnet:?xt=urn:btih:111111&dn=ABC-101-small">1.20GB</a></td></tr>
            <tr><td><a href="magnet:?xt=urn:btih:222222&dn=ABC-101-big">4.50GB</a></td></tr>"#
            .to_vec()
    } else if path.contains("gid=103") {
        br#"<tr><td><a href="magnet:?xt=urn:btih:333333&dn=ABC-103">2.00GB</a></td></tr>"#.to_vec()
    } else {
        b"<tr><td>no magnet</td></tr>".to_vec()
    }
}

fn base_options(base_url: String, output: std::path::PathBuf) -> CrawlOptions {
    CrawlOptions {
        base: base_url,
        explicit_base: true,
        output,
        delay_secs: 0.0,
        retry_delay_ms: 10,
        retry_count: 2,
        parallel: 2,
        ..CrawlOptions::default()
    }
}

#[tokio::test]
async fn crawls_end_to_end_and_loads_in_gallery() {
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            let ct = if path.ends_with(".jpg") {
                "image/jpeg"
            } else {
                "text/html"
            };
            (200, ct, body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    let options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    let (tx, mut rx) = mpsc::unbounded_channel();
    let cancel = CancellationToken::new();

    let summary = crawl(options, cancel, tx).await.unwrap();
    assert_eq!(summary.saved, 3);

    let mut saw_finished = false;
    while let Ok(event) = rx.try_recv() {
        if matches!(event, EngineEvent::Finished { saved: 3 }) {
            saw_finished = true;
        }
    }
    assert!(saw_finished);

    let gallery = load_gallery(dir.path());
    assert!(gallery.ok);
    assert_eq!(gallery.total, 3);
    let first = gallery
        .items
        .iter()
        .find(|item| item.code == "ABC-101")
        .unwrap();
    assert_eq!(first.magnet_links.len(), 1);
    assert!(first.magnet_links[0].link.contains("222222"));
    assert_eq!(first.magnet_links[0].size, "4.50GB");
    assert!(first.image_path.is_some());
}

#[tokio::test]
async fn respects_limit_nomag_allmag_nopic_and_search() {
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            (200, "text/html", body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    // 1. --limit 2 + --nomag + --allmag + --nopic backfills past ABC-102 (no magnet) to save ABC-101 & ABC-103!
    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.limit = 2;
    options.skip_empty_magnet = true;
    options.all_magnets = true;
    options.skip_images = true;
    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();
    assert_eq!(summary.saved, 2);

    let films = read_films(dir.path()).unwrap();
    assert_eq!(films.len(), 2);
    let first = films.iter().find(|f| f.title.starts_with("ABC-101")).unwrap();
    assert_eq!(first.magnet_links.len(), 2);
    assert!(films.iter().any(|f| f.title.starts_with("ABC-103")));
    assert!(!dir.path().join("ABC-101 First Film.jpg").exists());

    // 2. --search hits /search/sakura
    let search_dir = tempfile::tempdir().unwrap();
    let mut search_opts = base_options(server.base_url.clone(), search_dir.path().to_path_buf());
    search_opts.search = Some("sakura".into());
    search_opts.skip_images = true;
    let (tx2, _rx2) = mpsc::unbounded_channel();
    let search_summary = crawl(search_opts, CancellationToken::new(), tx2)
        .await
        .unwrap();
    assert_eq!(search_summary.saved, 1);
}

#[tokio::test]
async fn retries_transient_503_before_succeeding() {
    let hits = Arc::new(AtomicUsize::new(0));
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path == "/" && hits.fetch_add(1, Ordering::SeqCst) == 0 {
            return (503, "text/plain", b"busy".to_vec());
        }
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            (200, "text/html", body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.limit = 1;
    options.skip_images = true;
    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();
    assert_eq!(summary.saved, 1);
}

#[tokio::test]
async fn retries_429_rate_limit_on_magnet_ajax_and_recovers() {
    let ajax_hits = Arc::new(AtomicUsize::new(0));
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            let n = ajax_hits.fetch_add(1, Ordering::SeqCst);
            if n < 3 {
                return (429, "text/plain", b"Too Many Requests".to_vec());
            }
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            (200, "text/html", body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.limit = 1;
    options.skip_empty_magnet = true;
    options.skip_images = true;
    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();
    assert_eq!(summary.saved, 1);
    let films = read_films(dir.path()).unwrap();
    assert_eq!(films[0].magnet_links.len(), 1);
}

#[tokio::test]
async fn resolves_star_profile_and_sorts_by_hotness() {
    let server = start_mock_server(move |path, _req| {
        if path.starts_with("/searchstar/") {
            return (
                200,
                "text/html",
                r#"<html><body><a class="avatar-box" href="/star/rwt"><span>七沢みあ</span></a></body></html>"#
                    .as_bytes()
                    .to_vec(),
            );
        }
        if path == "/star/rwt" {
            return (
                200,
                "text/html",
                r#"<html><body>
                    <a class="movie-box" href="/COLD-001"><div class="item-tag"></div><date>COLD-001</date><date>2026-01-01</date></a>
                    <a class="movie-box" href="/HOT-999"><div class="item-tag"><button>高清</button><button>字幕</button></div><date>HOT-999</date><date>2026-02-02</date></a>
                </body></html>"#
                    .as_bytes()
                    .to_vec(),
            );
        }
        if path == "/star/rwt/2" {
            return (200, "text/html", b"<html><body></body></html>".to_vec());
        }
        if path == "/COLD-001" {
            return (
                200,
                "text/html",
                r#"<html><body><h3>COLD-001 Cold Film</h3><script>var gid=1; var uc=0; var img='/a.jpg';</script><div class="star-name"><a>七沢みあ</a></div></body></html>"#
                    .as_bytes()
                    .to_vec(),
            );
        }
        if path == "/HOT-999" {
            return (
                200,
                "text/html",
                r#"<html><body><h3>HOT-999 Hot Subtitled Film</h3><script>var gid=2; var uc=0; var img='/b.jpg';</script><div class="star-name"><a>七沢みあ</a></div></body></html>"#
                    .as_bytes()
                    .to_vec(),
            );
        }
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            if path.contains("gid=2") {
                return (
                    200,
                    "text/html",
                    br#"<a href="magnet:?xt=urn:btih:AAA&dn=HOT-999">8.00GB</a><a href="magnet:?xt=urn:btih:BBB&dn=HOT-999">4.00GB</a>"#.to_vec(),
                );
            }
            return (
                200,
                "text/html",
                br#"<a href="magnet:?xt=urn:btih:CCC&dn=COLD-001">1.00GB</a>"#.to_vec(),
            );
        }
        (404, "text/plain", b"not found".to_vec())
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.search = Some("七沢みあ".into());
    options.sort = CrawlSort::Hot;
    options.limit = 2;
    options.skip_images = true;
    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();
    assert_eq!(summary.saved, 2);

    let films = read_films(dir.path()).unwrap();
    assert_eq!(films[0].title, "HOT-999 Hot Subtitled Film");
    assert_eq!(films[0].release_date.as_deref(), Some("2026-02-02"));
    assert!(films[0].tags.iter().any(|t| t == "字幕"));
    assert!(films[0].hot_score.unwrap_or(0) > films[1].hot_score.unwrap_or(0));
}

#[tokio::test]
async fn cancels_promptly_mid_crawl_and_preserves_written_films() {
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            (200, "text/html", body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.delay_secs = 10.0;
    options.skip_images = true;
    let cancel = CancellationToken::new();
    let cancel_trigger = cancel.clone();
    let (tx, mut rx) = mpsc::unbounded_channel();

    let handle = tokio::spawn(async move { crawl(options, cancel, tx).await });
    // Cancel as soon as the first film is written (during the 10s inter-page delay).
    let mut saw_cancelled = false;
    while let Some(event) = rx.recv().await {
        match event {
            EngineEvent::Log { message, .. } if message.contains("已抓取") => {
                cancel_trigger.cancel();
            }
            EngineEvent::Cancelled => {
                saw_cancelled = true;
                break;
            }
            _ => {}
        }
    }
    let summary = handle.await.unwrap().unwrap();
    assert!(saw_cancelled);
    assert!(summary.saved >= 1);
    let persisted = read_films(dir.path()).unwrap();
    assert!(!persisted.is_empty());
}

#[tokio::test]
async fn cloudflare_without_browser_fails_with_clear_error() {
    std::env::set_var("JAV_CHROME_PATH", "");
    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options("http://127.0.0.1:9".into(), dir.path().to_path_buf());
    options.cloudflare = true;
    let (tx, mut rx) = mpsc::unbounded_channel();

    let err = crawl(options, CancellationToken::new(), tx)
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("Chrome") && msg.contains("Chromium"));
    let mut saw_failed = false;
    while let Ok(event) = rx.try_recv() {
        if let EngineEvent::Failed { message } = event {
            if message.contains("Chrome") {
                saw_failed = true;
            }
        }
    }
    assert!(saw_failed);
    std::env::remove_var("JAV_CHROME_PATH");
}

#[tokio::test]
async fn skips_existing_films_incrementally_without_refetching_details() {
    let abc101_hits = Arc::new(AtomicUsize::new(0));
    let abc101_hits_srv = abc101_hits.clone();
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path == "/ABC-101" {
            abc101_hits_srv.fetch_add(1, Ordering::SeqCst);
        }
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            (200, "text/html", body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    // Pre-seed filmData.json with ABC-101 so incremental crawl skips it cleanly.
    jav_core::files::write_film(
        dir.path(),
        &jav_core::FilmData {
            title: "ABC-101 First Film".into(),
            magnet_links: vec![jav_core::MagnetLink {
                link: "magnet:?xt=urn:btih:PREEXISTING".into(),
                size: "2.00GB".into(),
            }],
            category: vec!["Drama".into()],
            actress: vec!["Actor A".into()],
            ..jav_core::FilmData::default()
        },
    )
    .unwrap();

    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.skip_existing = true;
    options.limit = 1;
    options.skip_empty_magnet = true;
    options.skip_images = true;

    let (tx, mut rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();

    assert_eq!(
        abc101_hits.load(Ordering::SeqCst),
        0,
        "pre-existing ABC-101 should not be re-fetched"
    );
    assert_eq!(summary.saved, 1);
    assert!(summary.skipped >= 1);

    let mut saw_progress = false;
    let mut saw_film_saved = false;
    while let Ok(event) = rx.try_recv() {
        match event {
            EngineEvent::Progress(p) if p.phase == "done" => saw_progress = true,
            EngineEvent::FilmSaved { saved, .. } if saved == 1 => saw_film_saved = true,
            _ => {}
        }
    }
    assert!(saw_progress);
    assert!(saw_film_saved);

    let films = read_films(dir.path()).unwrap();
    assert_eq!(films.len(), 2);
    assert!(films.iter().any(|f| f.title.starts_with("ABC-101")));
    assert!(films.iter().any(|f| f.title.starts_with("ABC-103")));
}

#[tokio::test]
async fn crawls_batch_codes_with_direct_and_search_fallback() {
    let existing_hits = Arc::new(AtomicUsize::new(0));
    let existing_hits_srv = existing_hits.clone();
    let routes = Arc::new(fixture_routes());
    let server = start_mock_server(move |path, _req| {
        if path == "/OLD-001" {
            existing_hits_srv.fetch_add(1, Ordering::SeqCst);
        }
        if path == "/search/FALLBACK-103" {
            return (
                200,
                "text/html",
                b"<html><body><a class=\"movie-box\" href=\"/ABC-103\"><date>ABC-103</date></a></body></html>"
                    .to_vec(),
            );
        }
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (200, "text/html", mock_ajax(path));
        }
        if let Some(body) = routes.get(path) {
            (200, "text/html", body.clone())
        } else {
            (404, "text/plain", b"not found".to_vec())
        }
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    jav_core::files::write_film(
        dir.path(),
        &jav_core::FilmData {
            title: "OLD-001 Already There".into(),
            ..jav_core::FilmData::default()
        },
    )
    .unwrap();

    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.skip_existing = true;
    options.skip_images = true;
    options.codes = vec![
        "OLD-001".into(),
        "ABC-101".into(),
        "FALLBACK-103".into(),
    ];

    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();

    assert_eq!(existing_hits.load(Ordering::SeqCst), 0);
    assert_eq!(summary.skipped, 1);
    assert_eq!(summary.saved, 2);

    let films = read_films(dir.path()).unwrap();
    assert_eq!(films.len(), 3);
    assert!(films.iter().any(|f| f.title.starts_with("ABC-101")));
    assert!(films.iter().any(|f| f.title.starts_with("ABC-103")));
}

#[tokio::test]
async fn skips_more_than_five_existing_pages_and_reaches_new_film() {
    let server = start_mock_server(move |path, _req| {
        if path == "/" {
            return (
                200,
                "text/html",
                b"<html><body><a class=\"movie-box\" href=\"/OLD-101\">1</a></body></html>".to_vec(),
            );
        }
        if let Some(num) = path.strip_prefix("/page/").and_then(|s| s.parse::<u32>().ok()) {
            if (2..=6).contains(&num) {
                let html = format!(
                    "<html><body><a class=\"movie-box\" href=\"/OLD-10{num}\">{num}</a></body></html>"
                );
                return (200, "text/html", html.into_bytes());
            }
            if num == 7 {
                return (
                    200,
                    "text/html",
                    b"<html><body><a class=\"movie-box\" href=\"/NEW-707\">7</a></body></html>"
                        .to_vec(),
                );
            }
            return (200, "text/html", b"<html><body></body></html>".to_vec());
        }
        if path == "/NEW-707" {
            return (
                200,
                "text/html",
                br#"<html><body><h3>NEW-707 Fresh Film</h3><script>var gid=707; var uc=0; var img='/p.jpg';</script></body></html>"#
                    .to_vec(),
            );
        }
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (
                200,
                "text/html",
                br#"<a href="magnet:?xt=urn:btih:NEW707&dn=NEW-707">3.50GB</a>"#.to_vec(),
            );
        }
        (404, "text/plain", b"not found".to_vec())
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    for num in 1..=6 {
        jav_core::files::write_film(
            dir.path(),
            &jav_core::FilmData {
                title: format!("OLD-10{num} Existing"),
                ..jav_core::FilmData::default()
            },
        )
        .unwrap();
    }

    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.skip_existing = true;
    options.limit = 1;
    options.skip_images = true;

    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options, CancellationToken::new(), tx).await.unwrap();
    assert_eq!(summary.saved, 1);
    assert_eq!(summary.skipped, 6);

    let films = read_films(dir.path()).unwrap();
    assert!(films.iter().any(|f| f.title.starts_with("NEW-707")));
}

#[tokio::test]
async fn filters_sub_only_and_repairs_missing_posters() {
    let server = start_mock_server(move |path, _req| {
        if path == "/uncensored" {
            return (
                200,
                "text/html",
                r#"<html><body>
                    <a class="movie-box" href="/RAW-001"><div class="item-tag"><button>高清</button></div></a>
                    <a class="movie-box" href="/SUB-002"><div class="item-tag"><button>字幕</button></div></a>
                </body></html>"#
                    .as_bytes()
                    .to_vec(),
            );
        }
        if path == "/uncensored/page/2" {
            return (200, "text/html", b"<html><body></body></html>".to_vec());
        }
        if path == "/SUB-002" {
            return (
                200,
                "text/html",
                br#"<html><body><h3>SUB-002 Subtitled</h3><script>var gid=202; var uc=0; var img='/pics/sub002.jpg';</script></body></html>"#
                    .to_vec(),
            );
        }
        if path.starts_with("/ajax/uncledatoolsbyajax.php") {
            return (
                200,
                "text/html",
                br#"<a href="magnet:?xt=urn:btih:SUB002&dn=SUB-002">4.00GB</a>"#.to_vec(),
            );
        }
        if path == "/pics/sub002.jpg" {
            return (200, "image/jpeg", b"REPAIREDJPGDATA".to_vec());
        }
        (404, "text/plain", b"not found".to_vec())
    })
    .await;

    let dir = tempfile::tempdir().unwrap();
    let mut options = base_options(server.base_url.clone(), dir.path().to_path_buf());
    options.uncensored = true;
    options.sub_only = true;
    options.skip_images = true;

    let (tx, _rx) = mpsc::unbounded_channel();
    let summary = crawl(options.clone(), CancellationToken::new(), tx).await.unwrap();
    assert_eq!(summary.saved, 1);
    assert_eq!(summary.skipped, 1);

    // Gallery initially has no poster because skip_images=true.
    let before = load_gallery(dir.path());
    assert_eq!(before.total, 1);
    assert!(before.items[0].image_path.is_none());

    // Now repair missing posters!
    let mut repair_opts = options;
    repair_opts.skip_images = false;
    let (tx2, _rx2) = mpsc::unbounded_channel();
    let repaired = jav_core::repair_posters(repair_opts, CancellationToken::new(), tx2)
        .await
        .unwrap();
    assert_eq!(repaired.saved, 1);

    let after = load_gallery(dir.path());
    assert!(after.items[0].image_path.is_some());
}
