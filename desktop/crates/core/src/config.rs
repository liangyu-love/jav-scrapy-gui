use std::path::{Path, PathBuf};

use clap::{ArgAction, Args};

use crate::model::{CrawlSort, DEFAULT_BASE_URL};

pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_DELAY_SECS: f64 = 2.0;
pub const DEFAULT_PARALLEL: usize = 2;
pub const DEFAULT_RETRY_COUNT: u32 = 3;
pub const DEFAULT_RETRY_DELAY_MS: u64 = 1_000;

#[derive(Debug, Clone)]
pub struct CrawlOptions {
    pub parallel: usize,
    pub timeout_ms: u64,
    pub limit: u64,
    pub output: PathBuf,
    pub search: Option<String>,
    pub base: String,
    pub explicit_base: bool,
    pub proxy: Option<String>,
    pub delay_secs: f64,
    pub skip_empty_magnet: bool,
    pub all_magnets: bool,
    pub skip_images: bool,
    pub cookies: Option<String>,
    pub cloudflare: bool,
    pub strict_ssl: bool,
    pub debug: bool,
    pub sort: CrawlSort,
    pub skip_existing: bool,
    pub start_page: u32,
    pub codes: Vec<String>,
    pub uncensored: bool,
    pub sub_only: bool,
    pub retry_count: u32,
    pub retry_delay_ms: u64,
}

impl Default for CrawlOptions {
    fn default() -> Self {
        Self {
            parallel: DEFAULT_PARALLEL,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            limit: 0,
            output: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            search: None,
            base: DEFAULT_BASE_URL.to_string(),
            explicit_base: false,
            proxy: None,
            delay_secs: DEFAULT_DELAY_SECS,
            skip_empty_magnet: false,
            all_magnets: false,
            skip_images: false,
            cookies: None,
            cloudflare: false,
            strict_ssl: true,
            debug: false,
            sort: CrawlSort::Latest,
            skip_existing: false,
            start_page: 1,
            codes: Vec::new(),
            uncensored: false,
            sub_only: false,
            retry_count: DEFAULT_RETRY_COUNT,
            retry_delay_ms: DEFAULT_RETRY_DELAY_MS,
        }
    }
}

#[derive(Debug, Args, Default)]
pub struct CrawlArgs {
    /// 设置抓取并发连接数，默认值：2
    #[arg(short = 'p', long, default_value_t = DEFAULT_PARALLEL)]
    pub parallel: usize,
    /// 自定义连接超时时间(毫秒)。默认值：30000毫秒
    #[arg(short = 't', long)]
    pub timeout: Option<u64>,
    /// 设置抓取影片的数量上限，0为抓取全部影片。默认值：0
    #[arg(short = 'l', long, default_value_t = 0)]
    pub limit: u64,
    /// 设置磁链和封面抓取结果的保存位置，默认为当前工作目录
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,
    /// 搜索关键词，可只抓取搜索结果的磁链或封面
    #[arg(short = 's', long)]
    pub search: Option<String>,
    /// 自定义抓取的起始页
    #[arg(short = 'b', long)]
    pub base: Option<String>,
    /// 使用代理服务器, 例：-x http://127.0.0.1:8087
    #[arg(short = 'x', long)]
    pub proxy: Option<String>,
    /// 设置请求间隔时间(秒)。默认值：2秒
    #[arg(short = 'd', long)]
    pub delay: Option<f64>,
    /// 跳过没有磁力链接的影片
    #[arg(short = 'n', long, action = ArgAction::SetTrue)]
    pub nomag: bool,
    /// 抓取影片的所有磁链(默认只抓取文件体积最大的磁链)
    #[arg(short = 'a', long, action = ArgAction::SetTrue)]
    pub allmag: bool,
    /// 不抓取图片
    #[arg(short = 'N', long, action = ArgAction::SetTrue)]
    pub nopic: bool,
    /// 手动设置Cookies，格式: "key1=value1; key2=value2"
    #[arg(short = 'c', long)]
    pub cookies: Option<String>,
    /// 启用 Cloudflare 绕过功能
    #[arg(long, action = ArgAction::SetTrue)]
    pub cloudflare: bool,
    /// 禁用SSL证书严格验证（用于代理SSL证书问题）
    #[arg(long = "no-strict-ssl", action = ArgAction::SetTrue)]
    pub no_strict_ssl: bool,
    /// 启用调试日志
    #[arg(long, action = ArgAction::SetTrue)]
    pub debug: bool,
    /// 抓取排序方式: latest(默认最新) 或 hot(按热度优先)
    #[arg(long)]
    pub sort: Option<String>,
    /// 跳过目标目录 filmData.json 中已存在的作品（增量续抓）
    #[arg(long = "skip-existing", action = ArgAction::SetTrue)]
    pub skip_existing: bool,
    /// 指定列表起始页码，默认值：1
    #[arg(long = "start-page", default_value_t = 1)]
    pub start_page: u32,
    /// 批量指定番号列表（逗号/空格/换行分隔），例如: "SSIS-001,MIDE-949"
    #[arg(long)]
    pub codes: Option<String>,
    /// 抓取无码区内容 (/uncensored)
    #[arg(long, action = ArgAction::SetTrue)]
    pub uncensored: bool,
    /// 仅抓取带有中文字幕标签的影片
    #[arg(long = "sub-only", action = ArgAction::SetTrue)]
    pub sub_only: bool,
}

pub fn parse_crawl_args<I, T>(args: I) -> Result<CrawlArgs, String>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString>,
{
    use clap::Parser;
    #[derive(Parser)]
    #[command(name = "jav")]
    struct Wrapper {
        #[command(flatten)]
        crawl: CrawlArgs,
    }
    let mut argv = vec!["jav".into()];
    argv.extend(args.into_iter().map(Into::into));
    Wrapper::try_parse_from(argv)
        .map(|wrapper| wrapper.crawl)
        .map_err(|error| error.to_string())
}

pub fn options_from_parts(
    args: CrawlArgs,
    system_proxy: Option<String>,
    cached_bases: &[String],
) -> CrawlOptions {
    let mut options = CrawlOptions::default();
    options.parallel = args.parallel.max(1);
    if let Some(timeout) = args.timeout.filter(|value| *value > 0) {
        options.timeout_ms = timeout;
    }
    options.limit = args.limit;
    if let Some(output) = args.output {
        options.output = output;
    }
    options.search = args
        .search
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    options.proxy = args
        .proxy
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or(system_proxy);
    if let Some(delay) = args.delay {
        options.delay_secs = delay.max(0.0);
    }
    options.skip_empty_magnet = args.nomag;
    options.all_magnets = args.allmag;
    options.skip_images = args.nopic;
    options.cookies = args
        .cookies
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    options.cloudflare = args.cloudflare;
    options.strict_ssl = !args.no_strict_ssl;
    options.debug = args.debug;
    options.sort = match args.sort.as_deref().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("hot") | Some("popular") => CrawlSort::Hot,
        _ => CrawlSort::Latest,
    };
    options.skip_existing = args.skip_existing;
    options.start_page = args.start_page.max(1);
    options.codes = args
        .codes
        .as_deref()
        .map(parse_code_list)
        .unwrap_or_default();
    options.uncensored = args.uncensored;
    options.sub_only = args.sub_only;

    if let Some(base) = args
        .base
        .map(|value| normalize_base(&value))
        .filter(|value| !value.is_empty())
    {
        options.base = base;
        options.explicit_base = true;
    } else if !cached_bases.is_empty() {
        let index = random_index(cached_bases.len());
        options.base = normalize_base(&cached_bases[index]);
        options.explicit_base = false;
    }
    options
}

fn random_index(len: usize) -> usize {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};

    if len <= 1 {
        return 0;
    }
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hasher = RandomState::new().build_hasher();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    hasher.write_u128(nanos);
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    (hasher.finish() as usize) % len
}

pub fn normalize_base(value: &str) -> String {
    value.trim().trim_end_matches('/').to_string()
}

pub fn index_page_url(base: &str, search: Option<&str>, page: u32) -> String {
    index_page_url_with_mode(base, search, page, false)
}

pub fn index_page_url_with_mode(
    base: &str,
    search: Option<&str>,
    page: u32,
    uncensored: bool,
) -> String {
    let mut base = normalize_base(base);
    let already_scoped = base.contains("/genre/")
        || base.contains("/search/")
        || base.contains("/star/")
        || base.contains("/uncensored");
    if uncensored && !already_scoped {
        base = format!("{}/uncensored", origin_for(&base));
    }
    if let Some(keyword) = search.map(str::trim).filter(|value| !value.is_empty()) {
        let encoded = urlencoding_path(keyword);
        let prefix = if uncensored && !base.contains("/uncensored") {
            format!("{}/uncensored", origin_for(&base))
        } else if base.contains("/uncensored") {
            format!("{}/uncensored", origin_for(&base))
        } else {
            base
        };
        if page <= 1 {
            format!("{prefix}/search/{encoded}")
        } else {
            format!("{prefix}/search/{encoded}/{page}")
        }
    } else if base.contains("/genre/") || base.contains("/search/") || base.contains("/star/") {
        if page <= 1 {
            base
        } else {
            format!("{base}/{page}")
        }
    } else if page <= 1 {
        base
    } else {
        format!("{base}/page/{page}")
    }
}

pub fn search_star_url(base: &str, name: &str) -> String {
    search_star_url_with_mode(base, name, false)
}

pub fn search_star_url_with_mode(base: &str, name: &str, uncensored: bool) -> String {
    let origin = origin_for(base);
    let encoded = urlencoding_path(name.trim());
    if uncensored {
        format!("{origin}/uncensored/searchstar/{encoded}")
    } else {
        format!("{origin}/searchstar/{encoded}")
    }
}

pub fn direct_film_url(base: &str, code: &str) -> String {
    let origin = origin_for(base);
    let encoded = urlencoding_path(code.trim());
    format!("{origin}/{encoded}")
}

pub fn parse_code_list(raw: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for token in raw.split(|ch: char| {
        ch.is_whitespace() || matches!(ch, ',' | ';' | '，' | '；' | '、' | '|')
    }) {
        let cleaned = token.trim().trim_matches(|ch: char| {
            matches!(ch, '"' | '\'' | '[' | ']' | '(' | ')')
        });
        if cleaned.is_empty() {
            continue;
        }
        let upper = cleaned.to_ascii_uppercase();
        if seen.insert(upper.clone()) {
            out.push(upper);
        }
    }
    out
}

pub fn referer_for(base: &str) -> String {
    format!("{}/", origin_for(base))
}

pub fn origin_for(base: &str) -> String {
    match url::Url::parse(base) {
        Ok(url) if url.origin().is_tuple() => url.origin().ascii_serialization(),
        Ok(url) => format!("{}://{}", url.scheme(), url.host_str().unwrap_or_default()),
        Err(_) => normalize_base(base),
    }
}

fn urlencoding_path(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

pub fn backoff_ms(base_ms: u64, retry_index: u32) -> u64 {
    let mut delay = base_ms as f64;
    for _ in 0..retry_index {
        delay *= 1.5;
    }
    delay.min(30_000.0) as u64
}

pub fn home_dir() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
    } else {
        std::env::var_os("HOME").map(PathBuf::from)
    }
    .unwrap_or_else(|| PathBuf::from("."))
}

pub fn antiblock_path() -> PathBuf {
    home_dir().join(crate::model::ANTIBLOCK_FILE)
}

pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
    if !path.exists() {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_proxy_and_base_win() {
        let args = CrawlArgs {
            proxy: Some("http://user:1".into()),
            base: Some("https://example.test/".into()),
            parallel: 4,
            nomag: true,
            allmag: true,
            nopic: true,
            no_strict_ssl: true,
            ..CrawlArgs::default()
        };
        let options = options_from_parts(
            args,
            Some("http://system:9".into()),
            &["https://cache.test".into()],
        );
        assert_eq!(options.proxy.as_deref(), Some("http://user:1"));
        assert_eq!(options.base, "https://example.test");
        assert!(options.explicit_base);
        assert!(options.skip_empty_magnet);
        assert!(options.all_magnets);
        assert!(options.skip_images);
        assert!(!options.strict_ssl);
        assert_eq!(options.parallel, 4);
    }

    #[test]
    fn cache_base_is_used_when_the_user_omits_base() {
        let options = options_from_parts(
            CrawlArgs::default(),
            Some("http://127.0.0.1:7890".into()),
            &["https://mirror.example".into()],
        );
        assert_eq!(options.base, "https://mirror.example");
        assert!(!options.explicit_base);
        assert_eq!(options.proxy.as_deref(), Some("http://127.0.0.1:7890"));
    }

    #[test]
    fn search_and_list_urls() {
        assert_eq!(
            index_page_url("https://www.javbus.com/", None, 1),
            "https://www.javbus.com"
        );
        assert_eq!(
            index_page_url("https://www.javbus.com", None, 2),
            "https://www.javbus.com/page/2"
        );
        assert_eq!(
            index_page_url("https://www.javbus.com", Some("abc 1"), 1),
            "https://www.javbus.com/search/abc%201"
        );
        assert_eq!(
            index_page_url("https://www.javbus.com/genre/foo", None, 3),
            "https://www.javbus.com/genre/foo/3"
        );
        assert_eq!(
            origin_for("http://127.0.0.1:8080/page/1"),
            "http://127.0.0.1:8080"
        );
        assert_eq!(
            referer_for("http://127.0.0.1:8080/page/1"),
            "http://127.0.0.1:8080/"
        );
    }

    #[test]
    fn backoff_grows_by_one_and_a_half() {
        assert_eq!(backoff_ms(1000, 0), 1000);
        assert_eq!(backoff_ms(1000, 1), 1500);
        assert_eq!(backoff_ms(1000, 2), 2250);
    }

    #[test]
    fn parses_gui_argument_list() {
        let args = parse_crawl_args([
            "--limit",
            "10",
            "--timeout",
            "15000",
            "--nomag",
            "--proxy",
            "socks5://127.0.0.1:1080",
        ])
        .unwrap();
        assert_eq!(args.limit, 10);
        assert_eq!(args.timeout, Some(15000));
        assert!(args.nomag);
        assert_eq!(args.proxy.as_deref(), Some("socks5://127.0.0.1:1080"));
    }

    #[test]
    fn parses_incremental_and_batch_code_options() {
        let args = parse_crawl_args([
            "--skip-existing",
            "--start-page",
            "3",
            "--codes",
            "ssis-001, MIDE-949\nipx-811；SSIS-001",
        ])
        .unwrap();
        let options = options_from_parts(args, None, &[]);
        assert!(options.skip_existing);
        assert_eq!(options.start_page, 3);
        assert_eq!(
            options.codes,
            vec!["SSIS-001".to_string(), "MIDE-949".to_string(), "IPX-811".to_string()]
        );
        assert_eq!(
            direct_film_url("https://www.busjav.casa/star/abc", "MIDE-949"),
            "https://www.busjav.casa/MIDE-949"
        );
        assert_eq!(
            index_page_url_with_mode("https://www.javbus.com", None, 1, true),
            "https://www.javbus.com/uncensored"
        );
        assert_eq!(
            index_page_url_with_mode("https://www.javbus.com", None, 2, true),
            "https://www.javbus.com/uncensored/page/2"
        );
        assert_eq!(
            index_page_url_with_mode("https://www.javbus.com", Some("tokyo"), 1, true),
            "https://www.javbus.com/uncensored/search/tokyo"
        );
    }
}
