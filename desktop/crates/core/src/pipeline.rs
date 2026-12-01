use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{mpsc, oneshot, Semaphore};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::antiblock::{load_anti_block_urls, merge_anti_block_urls, urls_from_html};
use crate::cloudflare::{browser_missing_message, collect_cookies, find_browser};
use crate::config::{
    direct_film_url, index_page_url, index_page_url_with_mode, referer_for,
    search_star_url_with_mode, CrawlArgs, CrawlOptions,
};
use crate::error::{Error, Result};
use crate::files::{
    extract_code_from_url, extract_film_code, poster_filename, sort_films_by_hot, FilmStore,
};
use crate::http::{image_url, magnet_url, HttpClient};
use crate::magnets::parse_magnets_detailed;
use crate::model::{
    stage_limits, CrawlProgress, CrawlSort, EngineEvent, FilmData, LogLevel, Metadata,
};
use crate::parser::{
    parse_metadata, parse_page_cards, parse_star_profile_url, resolve_link, IndexCard,
};
use crate::proxy::detect_system_proxy;

#[derive(Debug, Clone, Copy)]
pub struct CrawlSummary {
    pub saved: u64,
    pub scheduled: u64,
    pub skipped: u64,
    pub failed: u64,
}

#[derive(Debug, Clone)]
enum DetailOutcome {
    Saved(String),
    Skipped,
    Failed,
}

struct FileWriteRequest {
    film: FilmData,
    reply: oneshot::Sender<WriteReply>,
}

enum WriteReply {
    Saved,
    Duplicate,
    Error,
}

pub fn prepare_crawl(args: CrawlArgs) -> CrawlOptions {
    let cache = if args
        .base
        .as_ref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        Vec::new()
    } else {
        load_anti_block_urls()
    };
    crate::config::options_from_parts(args, detect_system_proxy(), &cache)
}

pub fn prepare_update() -> CrawlOptions {
    prepare_crawl(CrawlArgs::default())
}

pub async fn crawl(
    options: CrawlOptions,
    cancel: CancellationToken,
    tx: mpsc::UnboundedSender<EngineEvent>,
) -> Result<CrawlSummary> {
    if options.cloudflare && find_browser().is_none() {
        return Err(emit_fail(&tx, browser_missing_message()));
    }
    let started_at = Instant::now();
    let extra_cookie = if options.cloudflare {
        let browser = find_browser().expect("browser checked above");
        log(
            &tx,
            LogLevel::Info,
            "正在通过本机浏览器完成年龄验证，并取回 Cookie",
        );
        Some(
            collect_cookies(&browser, &options.base, options.proxy.as_deref(), &cancel)
                .await
                .map_err(|error| {
                    if cancel.is_cancelled() {
                        let _ = tx.send(EngineEvent::Cancelled);
                        error
                    } else {
                        emit_fail(&tx, error)
                    }
                })?,
        )
    } else {
        None
    };

    let client = HttpClient::new(&options, extra_cookie)
        .map_err(|error| emit_fail(&tx, error))?
        .with_events(tx.clone());
    let limits = stage_limits(options.parallel);

    // Open in-memory film store once so file writes are atomic and incremental skip is O(1).
    let store = FilmStore::open(options.output.clone());
    let existing_codes = if options.skip_existing {
        store.existing_codes()
    } else {
        HashSet::new()
    };

    log(&tx, LogLevel::Info, "开始抓取 Jav 影片...");
    if options.skip_existing && !existing_codes.is_empty() {
        log(
            &tx,
            LogLevel::Info,
            format!(
                "已开启增量去重：本地片库已有 {} 部作品，抓取时自动跳过",
                store.len()
            ),
        );
    }
    log(
        &tx,
        LogLevel::Info,
        format!(
            "并发配置: 索引 {}, 详情 {}, 写入 {}, 图片 {}",
            limits.index, limits.detail, limits.files, limits.images
        ),
    );

    let (file_tx, file_rx) = mpsc::channel::<FileWriteRequest>(limits.files.max(1) * 4);
    let (image_tx, image_rx) = mpsc::channel::<Metadata>(limits.images.max(1) * 4);
    let saved_total = Arc::new(AtomicU64::new(0));
    let file_handle = tokio::spawn(file_worker(
        file_rx,
        store,
        saved_total.clone(),
        tx.clone(),
    ));
    let image_handle = tokio::spawn(image_worker(
        image_rx,
        client.clone_handle(),
        limits.images,
        options.output.clone(),
        options.base.clone(),
        tx.clone(),
        cancel.clone(),
    ));

    let (scheduled, skipped, failed, effective_target, fatal) = if !options.codes.is_empty() {
        run_batch_codes(
            &options,
            &client,
            limits.detail,
            &existing_codes,
            started_at,
            file_tx.clone(),
            image_tx.clone(),
            tx.clone(),
            cancel.clone(),
        )
        .await
    } else {
        run_index_crawl(
            &options,
            &client,
            limits.detail,
            &existing_codes,
            started_at,
            file_tx.clone(),
            image_tx.clone(),
            tx.clone(),
            cancel.clone(),
        )
        .await
    };

    drop(file_tx);
    drop(image_tx);
    let _ = file_handle.await;
    let _ = image_handle.await;
    let saved = saved_total.load(Ordering::Relaxed);

    if cancel.is_cancelled() {
        let _ = tx.send(EngineEvent::Cancelled);
        return Ok(CrawlSummary {
            saved,
            scheduled,
            skipped,
            failed,
        });
    }
    if saved == 0 {
        if let Some(message) = fatal {
            return Err(emit_fail(&tx, message));
        }
    }
    if options.sort == CrawlSort::Hot && saved > 1 {
        if let Err(error) = sort_films_by_hot(&options.output) {
            log(
                &tx,
                LogLevel::Warn,
                format!("按热度重排结果文件失败: {error}"),
            );
        }
    }

    emit_progress(
        &tx,
        started_at,
        saved,
        effective_target,
        skipped,
        failed,
        0,
        options.start_page,
        None,
        "done",
    );
    if saved == 0 && skipped > 0 && failed == 0 {
        log(
            &tx,
            LogLevel::Info,
            format!("抓取完成：所选影片均已存在或已跳过（共跳过 {skipped} 部）"),
        );
    } else {
        log(
            &tx,
            LogLevel::Info,
            format!("抓取完成，共写入 {saved} 部影片（跳过 {skipped}，失败 {failed}）"),
        );
    }
    let _ = tx.send(EngineEvent::Finished { saved });
    Ok(CrawlSummary {
        saved,
        scheduled,
        skipped,
        failed,
    })
}

#[allow(clippy::too_many_arguments)]
async fn run_batch_codes(
    options: &CrawlOptions,
    client: &HttpClient,
    detail_concurrency: usize,
    existing_codes: &HashSet<String>,
    started_at: Instant,
    file_tx: mpsc::Sender<FileWriteRequest>,
    image_tx: mpsc::Sender<Metadata>,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) -> (u64, u64, u64, u64, Option<String>) {
    let mut pending_codes = VecDeque::new();
    let mut skipped = 0u64;
    for code in &options.codes {
        if options.skip_existing && existing_codes.contains(code) {
            skipped += 1;
            log(&tx, LogLevel::Info, format!("跳过片库已有番号: {code}"));
        } else {
            pending_codes.push_back(code.clone());
        }
    }

    let target = pending_codes.len() as u64;
    log(
        &tx,
        LogLevel::Info,
        format!(
            "批量番号模式：共 {} 个番号，需抓取 {} 个（已跳过 {} 个片库已有）",
            options.codes.len(),
            target,
            skipped
        ),
    );
    if target > 0 {
        log(&tx, LogLevel::Info, format!("目标抓取数量: {target}"));
    }

    emit_progress(
        &tx,
        started_at,
        0,
        target,
        skipped,
        0,
        0,
        1,
        None,
        "fetching",
    );

    if pending_codes.is_empty() {
        return (0, skipped, 0, 0, None);
    }

    let detail_limit = Arc::new(Semaphore::new(detail_concurrency.max(1)));
    let mut tasks: JoinSet<DetailOutcome> = JoinSet::new();
    let mut scheduled = 0u64;
    let mut saved = 0u64;
    let mut failed = 0u64;
    let mut in_flight = 0usize;

    loop {
        if cancel.is_cancelled() {
            break;
        }
        let budget = detail_concurrency.max(1).saturating_sub(in_flight);
        for _ in 0..budget {
            let Some(code) = pending_codes.pop_front() else {
                break;
            };
            if cancel.is_cancelled() {
                break;
            }
            scheduled += 1;
            in_flight += 1;
            let permit = detail_limit.clone();
            let client_task = client.clone_handle();
            let base = options.base.clone();
            let all_magnets = options.all_magnets;
            let skip_empty = options.skip_empty_magnet;
            let skip_images = options.skip_images;
            let file_tx = file_tx.clone();
            let image_tx = image_tx.clone();
            let tx = tx.clone();
            let cancel = cancel.clone();
            tasks.spawn(async move {
                let Ok(_permit) = permit.acquire().await else {
                    return DetailOutcome::Skipped;
                };
                if cancel.is_cancelled() {
                    return DetailOutcome::Skipped;
                }
                process_code_target(
                    client_task,
                    code,
                    base,
                    all_magnets,
                    skip_empty,
                    skip_images,
                    file_tx,
                    image_tx,
                    tx,
                    cancel,
                )
                .await
            });
        }

        if in_flight > 0 {
            tokio::select! {
                _ = cancel.cancelled() => break,
                joined = tasks.join_next() => {
                    match joined {
                        Some(Ok(outcome)) => {
                            in_flight = in_flight.saturating_sub(1);
                            let mut last_title = None;
                            match outcome {
                                DetailOutcome::Saved(title) => {
                                    saved += 1;
                                    last_title = Some(title);
                                }
                                DetailOutcome::Skipped => skipped += 1,
                                DetailOutcome::Failed => failed += 1,
                            }
                            emit_progress(
                                &tx,
                                started_at,
                                saved,
                                target,
                                skipped,
                                failed,
                                in_flight,
                                1,
                                last_title,
                                "fetching",
                            );
                        }
                        Some(Err(_)) => {
                            in_flight = in_flight.saturating_sub(1);
                            failed += 1;
                        }
                        None => in_flight = 0,
                    }
                }
            }
        } else {
            break;
        }
    }

    while tasks.join_next().await.is_some() {}
    (scheduled, skipped, failed, target, None)
}

#[allow(clippy::too_many_arguments)]
async fn run_index_crawl(
    options: &CrawlOptions,
    client: &HttpClient,
    detail_concurrency: usize,
    existing_codes: &HashSet<String>,
    started_at: Instant,
    file_tx: mpsc::Sender<FileWriteRequest>,
    image_tx: mpsc::Sender<Metadata>,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) -> (u64, u64, u64, u64, Option<String>) {
    if options.limit > 0 {
        log(&tx, LogLevel::Info, format!("目标抓取数量: {}", options.limit));
    }
    if options.sort == CrawlSort::Hot {
        log(
            &tx,
            LogLevel::Info,
            "排序模式: 按热度优先（优先含字幕/高清/多磁链热门作品）",
        );
    }
    if options.start_page > 1 {
        log(
            &tx,
            LogLevel::Info,
            format!("起始页码: 第 {} 页", options.start_page),
        );
    }
    if options.uncensored {
        log(&tx, LogLevel::Info, "抓取分区: 无码区 (/uncensored)");
    }
    if options.sub_only {
        log(&tx, LogLevel::Info, "字幕过滤: 仅抓取含中文字幕标签的作品");
    }

    // If searching a person/actress name, try resolving her dedicated /star/<id> page first.
    let mut effective_base = options.base.clone();
    let mut effective_search = options.search.clone();
    if let Some(keyword) = options.search.as_deref() {
        if looks_like_person_name(keyword) {
            let star_search = search_star_url_with_mode(&options.base, keyword, options.uncensored);
            log(
                &tx,
                LogLevel::Debug,
                format!("尝试匹配演员专属主页: {star_search}"),
            );
            if let Ok(html) = client.get_text(&star_search, false, &cancel).await {
                if let Some(star_href) = parse_star_profile_url(&html, keyword) {
                    let star_url = resolve_link(&options.base, &star_href);
                    log(
                        &tx,
                        LogLevel::Info,
                        format!("已自动匹配演员主页: {star_url}"),
                    );
                    effective_base = star_url;
                    effective_search = None;
                }
            }
        }
    }
    log(&tx, LogLevel::Info, format!("起始页: {effective_base}"));

    let detail_limit = Arc::new(Semaphore::new(detail_concurrency.max(1)));
    let mut details: JoinSet<DetailOutcome> = JoinSet::new();
    let mut queue: VecDeque<(String, IndexCard)> = VecDeque::new();
    let mut seen_links: HashSet<String> = HashSet::new();
    let mut page = options.start_page.max(1);
    let mut pages_fetched = 0u32;
    let mut exhausted = false;
    let mut scheduled = 0u64;
    let mut accepted_saved = 0u64;
    let mut skipped = 0u64;
    let mut failed = 0u64;
    let mut in_flight = 0usize;
    let mut fatal: Option<String> = None;

    emit_progress(
        &tx,
        started_at,
        0,
        options.limit,
        0,
        0,
        0,
        page,
        None,
        "scanning",
    );

    // When sorting by hotness with a limit, pre-scan up to 3 pages to build a hotter candidate pool.
    let prescan_pages: u32 = if options.sort == CrawlSort::Hot && options.limit > 0 {
        3
    } else {
        1
    };

    loop {
        if cancel.is_cancelled() {
            break;
        }
        if options.limit > 0 && accepted_saved >= options.limit {
            break;
        }

        // Refill candidate queue from index pages when empty and more items are needed.
        if queue.is_empty() && !exhausted {
            const MAX_CONSECUTIVE_SKIPPED_PAGES: u32 = 20;
            let pages_to_read = if pages_fetched == 0 { prescan_pages } else { 1 };
            let mut batch: Vec<(String, IndexCard)> = Vec::new();
            let mut empty_pages_in_row = 0u32;
            let mut step = 0u32;
            while step < pages_to_read
                || (batch.is_empty() && empty_pages_in_row < MAX_CONSECUTIVE_SKIPPED_PAGES)
            {
                if cancel.is_cancelled() {
                    break;
                }
                if pages_fetched > 0 && options.delay_secs > 0.0 {
                    let delay = Duration::from_secs_f64(options.delay_secs);
                    log(
                        &tx,
                        LogLevel::Info,
                        format!("等待 {} 秒后继续抓取下一页...", options.delay_secs),
                    );
                    tokio::select! {
                        _ = cancel.cancelled() => break,
                        _ = tokio::time::sleep(delay) => {}
                    }
                }
                let page_url = index_page_url_with_mode(
                    &effective_base,
                    effective_search.as_deref(),
                    page,
                    options.uncensored,
                );
                log(&tx, LogLevel::Info, format!("正在抓取第{page}页: {page_url}"));
                let html = match client.get_text(&page_url, false, &cancel).await {
                    Ok(html) => html,
                    Err(error) => {
                        if !cancel.is_cancelled() {
                            let message = format!("抓取第{page}页时出错: {error}");
                            log(&tx, LogLevel::Error, message.clone());
                            fatal = Some(message);
                        }
                        exhausted = true;
                        break;
                    }
                };
                pages_fetched += 1;
                let cards = parse_page_cards(&html);
                if cards.is_empty() {
                    log(&tx, LogLevel::Warn, format!("第{page}页没有影片，停止翻页"));
                    exhausted = true;
                    break;
                }

                let total_on_page = cards.len();
                let mut page_skipped = 0u64;
                let mut page_added = 0u64;
                for card in cards {
                    let resolved = resolve_link(&page_url, &card.href);
                    if !seen_links.insert(resolved.clone()) {
                        continue;
                    }
                    if options.skip_existing && is_card_existing(&resolved, existing_codes) {
                        skipped += 1;
                        page_skipped += 1;
                        continue;
                    }
                    if options.sub_only && !card.tags.iter().any(|t| t.contains("字幕")) {
                        skipped += 1;
                        page_skipped += 1;
                        continue;
                    }
                    batch.push((resolved, card));
                    page_added += 1;
                }

                if page_skipped > 0 {
                    log(
                        &tx,
                        LogLevel::Info,
                        format!(
                            "第{page}页共{total_on_page}部影片（自动跳过{page_skipped}部片库已有，新增{page_added}部候选）"
                        ),
                    );
                } else {
                    log(
                        &tx,
                        LogLevel::Info,
                        format!("第{page}页抓取到{total_on_page}部影片"),
                    );
                }

                emit_progress(
                    &tx,
                    started_at,
                    accepted_saved,
                    options.limit,
                    skipped,
                    failed,
                    in_flight,
                    page,
                    None,
                    "scanning",
                );

                page += 1;
                step += 1;
                if page_added == 0 {
                    empty_pages_in_row += 1;
                    if empty_pages_in_row >= MAX_CONSECUTIVE_SKIPPED_PAGES {
                        log(
                            &tx,
                            LogLevel::Warn,
                            format!(
                                "已连续跳过 {MAX_CONSECUTIVE_SKIPPED_PAGES} 页本地片库已有作品，停止继续翻页（可在高级设置调大「起始页码」继续向后抓取）"
                            ),
                        );
                        exhausted = true;
                        break;
                    }
                } else {
                    empty_pages_in_row = 0;
                }
                if options.limit > 0
                    && step < pages_to_read
                    && batch.len() as u64 >= options.limit * 2
                {
                    break;
                }
            }
            if options.sort == CrawlSort::Hot && batch.len() > 1 {
                batch.sort_by(|left, right| right.1.hot_hint.cmp(&left.1.hot_hint));
                log(
                    &tx,
                    LogLevel::Info,
                    format!(
                        "已按热度预筛 {} 部候选影片，优先抓取含字幕/高清作品",
                        batch.len()
                    ),
                );
            }
            queue.extend(batch);
        }

        // Spawn detail tasks up to concurrency and remaining needed count.
        let spawn_budget = if options.limit == 0 {
            detail_concurrency.max(1).saturating_sub(in_flight)
        } else {
            let needed = options.limit.saturating_sub(accepted_saved) as usize;
            needed
                .min(detail_concurrency.max(1))
                .saturating_sub(in_flight)
        };

        for _ in 0..spawn_budget {
            let Some((link, card)) = queue.pop_front() else {
                break;
            };
            if cancel.is_cancelled() {
                break;
            }
            scheduled += 1;
            in_flight += 1;
            let permit = detail_limit.clone();
            let client_task = client.clone_handle();
            let file_tx = file_tx.clone();
            let image_tx = image_tx.clone();
            let tx = tx.clone();
            let cancel = cancel.clone();
            let base = options.base.clone();
            let all_magnets = options.all_magnets;
            let skip_empty = options.skip_empty_magnet;
            let skip_images = options.skip_images;
            details.spawn(async move {
                let Ok(_permit) = permit.acquire().await else {
                    return DetailOutcome::Skipped;
                };
                if cancel.is_cancelled() {
                    return DetailOutcome::Skipped;
                }
                process_detail(
                    client_task,
                    link,
                    card,
                    base,
                    all_magnets,
                    skip_empty,
                    skip_images,
                    file_tx,
                    image_tx,
                    tx,
                    cancel,
                )
                .await
            });
        }

        if in_flight > 0 {
            tokio::select! {
                _ = cancel.cancelled() => break,
                joined = details.join_next() => {
                    match joined {
                        Some(Ok(outcome)) => {
                            in_flight = in_flight.saturating_sub(1);
                            let mut last_title = None;
                            match outcome {
                                DetailOutcome::Saved(title) => {
                                    accepted_saved += 1;
                                    last_title = Some(title);
                                }
                                DetailOutcome::Skipped => skipped += 1,
                                DetailOutcome::Failed => failed += 1,
                            }
                            emit_progress(
                                &tx,
                                started_at,
                                accepted_saved,
                                options.limit,
                                skipped,
                                failed,
                                in_flight,
                                page.saturating_sub(1).max(1),
                                last_title,
                                "fetching",
                            );
                        }
                        Some(Err(_)) => {
                            in_flight = in_flight.saturating_sub(1);
                            failed += 1;
                        }
                        None => {
                            in_flight = 0;
                        }
                    }
                }
            }
        } else if exhausted || queue.is_empty() {
            break;
        }
    }

    while details.join_next().await.is_some() {}
    (scheduled, skipped, failed, options.limit, fatal)
}

pub async fn update_antiblock(
    options: CrawlOptions,
    cancel: CancellationToken,
    tx: mpsc::UnboundedSender<EngineEvent>,
) -> Result<usize> {
    log(&tx, LogLevel::Info, "开始检测最新防屏蔽地址...");
    let client = HttpClient::new(&options, None)
        .map_err(|error| emit_fail(&tx, error))?
        .with_events(tx.clone());
    let html = match client.get_text(&options.base, false, &cancel).await {
        Ok(html) => html,
        Err(error) => {
            if cancel.is_cancelled() {
                let _ = tx.send(EngineEvent::Cancelled);
                return Ok(0);
            }
            return Err(emit_fail(&tx, error));
        }
    };
    let found = urls_from_html(&html);
    let total = merge_anti_block_urls(&found).map_err(|error| emit_fail(&tx, error))?;
    if found.is_empty() {
        log(
            &tx,
            LogLevel::Warn,
            format!("未找到新的防屏蔽地址，当前缓存共 {total} 个"),
        );
    } else {
        log(
            &tx,
            LogLevel::Info,
            format!("检测到 {} 个防屏蔽地址，缓存现有 {total} 个", found.len()),
        );
    }
    let _ = tx.send(EngineEvent::Finished {
        saved: total as u64,
    });
    Ok(total)
}

/// Scan an existing gallery directory and download covers for films that currently lack a local poster.
pub async fn repair_posters(
    options: CrawlOptions,
    cancel: CancellationToken,
    tx: mpsc::UnboundedSender<EngineEvent>,
) -> Result<CrawlSummary> {
    let gallery = crate::results::load_gallery(&options.output);
    if !gallery.ok {
        return Err(emit_fail(
            &tx,
            gallery
                .error
                .unwrap_or_else(|| "未能读取片库 filmData.json".to_string()),
        ));
    }
    let missing: Vec<(String, String)> = gallery
        .items
        .into_iter()
        .filter(|item| item.image_path.is_none())
        .filter_map(|item| {
            let code = if !item.code.trim().is_empty() {
                item.code
            } else {
                extract_film_code(&item.title)?
            };
            Some((item.title, code))
        })
        .collect();

    let target = missing.len() as u64;
    let started_at = Instant::now();
    if missing.is_empty() {
        log(&tx, LogLevel::Info, "片库内所有影片均已有本地封面，无需补全");
        emit_progress(&tx, started_at, 0, 0, 0, 0, 0, 1, None, "done");
        let _ = tx.send(EngineEvent::Finished { saved: 0 });
        return Ok(CrawlSummary {
            saved: 0,
            scheduled: 0,
            skipped: 0,
            failed: 0,
        });
    }

    log(
        &tx,
        LogLevel::Info,
        format!("检测到 {target} 部影片缺少本地封面，开始自动补全..."),
    );
    let client = HttpClient::new(&options, None)
        .map_err(|error| emit_fail(&tx, error))?
        .with_events(tx.clone());
    let concurrency = stage_limits(options.parallel).detail.max(1);
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let mut tasks: JoinSet<DetailOutcome> = JoinSet::new();
    let mut pending: VecDeque<(String, String)> = missing.into();
    let mut saved = 0u64;
    let mut skipped = 0u64;
    let mut failed = 0u64;
    let mut scheduled = 0u64;
    let mut in_flight = 0usize;

    emit_progress(&tx, started_at, 0, target, 0, 0, 0, 1, None, "fetching");

    loop {
        if cancel.is_cancelled() {
            break;
        }
        let budget = concurrency.saturating_sub(in_flight);
        for _ in 0..budget {
            let Some((title, code)) = pending.pop_front() else {
                break;
            };
            scheduled += 1;
            in_flight += 1;
            let permit = semaphore.clone();
            let client = client.clone_handle();
            let base = options.base.clone();
            let output = options.output.clone();
            let tx = tx.clone();
            let cancel = cancel.clone();
            tasks.spawn(async move {
                let Ok(_permit) = permit.acquire().await else {
                    return DetailOutcome::Skipped;
                };
                if cancel.is_cancelled() {
                    return DetailOutcome::Skipped;
                }
                repair_single_poster(client, title, code, base, output, tx, cancel).await
            });
        }

        if in_flight > 0 {
            tokio::select! {
                _ = cancel.cancelled() => break,
                joined = tasks.join_next() => {
                    match joined {
                        Some(Ok(outcome)) => {
                            in_flight = in_flight.saturating_sub(1);
                            let mut last_title = None;
                            match outcome {
                                DetailOutcome::Saved(title) => {
                                    saved += 1;
                                    let code = extract_film_code(&title);
                                    let _ = tx.send(EngineEvent::FilmSaved {
                                        title: title.clone(),
                                        code,
                                        saved,
                                    });
                                    last_title = Some(title);
                                }
                                DetailOutcome::Skipped => skipped += 1,
                                DetailOutcome::Failed => failed += 1,
                            }
                            emit_progress(
                                &tx,
                                started_at,
                                saved,
                                target,
                                skipped,
                                failed,
                                in_flight,
                                1,
                                last_title,
                                "fetching",
                            );
                        }
                        Some(Err(_)) => {
                            in_flight = in_flight.saturating_sub(1);
                            failed += 1;
                        }
                        None => in_flight = 0,
                    }
                }
            }
        } else {
            break;
        }
    }

    while tasks.join_next().await.is_some() {}
    if cancel.is_cancelled() {
        let _ = tx.send(EngineEvent::Cancelled);
        return Ok(CrawlSummary {
            saved,
            scheduled,
            skipped,
            failed,
        });
    }

    emit_progress(&tx, started_at, saved, target, skipped, failed, 0, 1, None, "done");
    log(
        &tx,
        LogLevel::Info,
        format!("封面补全完成：成功补全 {saved} 张，跳过 {skipped}，失败 {failed}"),
    );
    let _ = tx.send(EngineEvent::Finished { saved });
    Ok(CrawlSummary {
        saved,
        scheduled,
        skipped,
        failed,
    })
}

async fn repair_single_poster(
    client: HttpClient,
    title: String,
    code: String,
    base: String,
    output: std::path::PathBuf,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) -> DetailOutcome {
    let direct_url = direct_film_url(&base, &code);
    let mut metadata_opt = None;
    if let Ok(html) = client.get_text(&direct_url, false, &cancel).await {
        if let Ok(meta) = parse_metadata(&html) {
            metadata_opt = Some(meta);
        }
    }
    if metadata_opt.is_none() && !cancel.is_cancelled() {
        for uncensored in [false, true] {
            if cancel.is_cancelled() || metadata_opt.is_some() {
                break;
            }
            let search_url = index_page_url_with_mode(&base, Some(&code), 1, uncensored);
            if let Ok(html) = client.get_text(&search_url, false, &cancel).await {
                let cards = parse_page_cards(&html);
                let target_upper = code.to_ascii_uppercase();
                if let Some(card) = cards
                    .iter()
                    .find(|card| {
                        let resolved = resolve_link(&search_url, &card.href);
                        extract_code_from_url(&resolved)
                            .map(|c| c == target_upper)
                            .unwrap_or(false)
                    })
                    .or_else(|| cards.first())
                {
                    let link = resolve_link(&search_url, &card.href);
                    if let Ok(detail_html) = client.get_text(&link, false, &cancel).await {
                        if let Ok(meta) = parse_metadata(&detail_html) {
                            metadata_opt = Some(meta);
                        }
                    }
                }
            }
        }
    }
    let Some(metadata) = metadata_opt else {
        log(&tx, LogLevel::Warn, format!("未能找到封面源: {code}"));
        return DetailOutcome::Failed;
    };
    let url = image_url(&base, &metadata.img);
    let path = output.join(poster_filename(&title));
    let referer = referer_for(&base);
    match client.download(&url, &path, &referer, &cancel).await {
        Ok(true) => {
            log(&tx, LogLevel::Info, format!("已补全封面: {title}"));
            DetailOutcome::Saved(title)
        }
        Ok(false) => DetailOutcome::Skipped,
        Err(error) => {
            if !cancel.is_cancelled() {
                log(&tx, LogLevel::Warn, format!("补全封面失败: {title}: {error}"));
            }
            DetailOutcome::Failed
        }
    }
}

fn is_card_existing(resolved_url: &str, existing_codes: &HashSet<String>) -> bool {
    extract_code_from_url(resolved_url)
        .map(|code| existing_codes.contains(&code))
        .unwrap_or(false)
}

fn looks_like_person_name(keyword: &str) -> bool {
    let trimmed = keyword.trim();
    if trimmed.is_empty() || trimmed.len() > 40 {
        return false;
    }
    if trimmed
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return false;
    }
    true
}

#[allow(clippy::too_many_arguments)]
async fn process_code_target(
    client: HttpClient,
    code: String,
    base: String,
    all_magnets: bool,
    skip_empty: bool,
    skip_images: bool,
    file_tx: mpsc::Sender<FileWriteRequest>,
    image_tx: mpsc::Sender<Metadata>,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) -> DetailOutcome {
    let direct_url = direct_film_url(&base, &code);
    log(
        &tx,
        LogLevel::Info,
        format!("按番号直达详情页: {code} ({direct_url})"),
    );

    if let Ok(html) = client.get_text(&direct_url, false, &cancel).await {
        if let Ok(metadata) = parse_metadata(&html) {
            let empty_card = IndexCard {
                href: direct_url.clone(),
                release_date: None,
                tags: Vec::new(),
                hot_hint: 0,
            };
            return finalize_metadata(
                client,
                metadata,
                empty_card,
                base,
                all_magnets,
                skip_empty,
                skip_images,
                file_tx,
                image_tx,
                tx,
                cancel,
            )
            .await;
        }
    }

    if cancel.is_cancelled() {
        return DetailOutcome::Skipped;
    }

    // Fallback: search by code if direct URL did not resolve cleanly.
    let search_url = index_page_url(&base, Some(&code), 1);
    log(
        &tx,
        LogLevel::Info,
        format!("直达未命中，尝试搜索番号: {code} ({search_url})"),
    );
    let html = match client.get_text(&search_url, false, &cancel).await {
        Ok(html) => html,
        Err(error) => {
            if !cancel.is_cancelled() {
                log(
                    &tx,
                    LogLevel::Error,
                    format!("搜索番号失败: {code}: {error}"),
                );
            }
            return DetailOutcome::Failed;
        }
    };
    let cards = parse_page_cards(&html);
    let target_upper = code.to_ascii_uppercase();
    let chosen = cards
        .iter()
        .find(|card| {
            let resolved = resolve_link(&search_url, &card.href);
            extract_code_from_url(&resolved)
                .map(|c| c == target_upper)
                .unwrap_or(false)
        })
        .or_else(|| cards.first())
        .cloned();

    let Some(card) = chosen else {
        log(&tx, LogLevel::Warn, format!("未找到番号对应影片: {code}"));
        return DetailOutcome::Failed;
    };
    let link = resolve_link(&search_url, &card.href);
    process_detail(
        client,
        link,
        card,
        base,
        all_magnets,
        skip_empty,
        skip_images,
        file_tx,
        image_tx,
        tx,
        cancel,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn process_detail(
    client: HttpClient,
    link: String,
    card: IndexCard,
    base: String,
    all_magnets: bool,
    skip_empty: bool,
    skip_images: bool,
    file_tx: mpsc::Sender<FileWriteRequest>,
    image_tx: mpsc::Sender<Metadata>,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) -> DetailOutcome {
    log(&tx, LogLevel::Info, format!("开始处理详情页: {link}"));
    let html = match client.get_text(&link, false, &cancel).await {
        Ok(html) => html,
        Err(error) => {
            if !cancel.is_cancelled() {
                log(
                    &tx,
                    LogLevel::Error,
                    format!("处理详情页失败: {link}: {error}"),
                );
            }
            return DetailOutcome::Failed;
        }
    };
    let metadata = match parse_metadata(&html) {
        Ok(metadata) => metadata,
        Err(error) => {
            log(
                &tx,
                LogLevel::Warn,
                format!("解析详情页失败: {link}: {error}"),
            );
            return DetailOutcome::Failed;
        }
    };
    finalize_metadata(
        client,
        metadata,
        card,
        base,
        all_magnets,
        skip_empty,
        skip_images,
        file_tx,
        image_tx,
        tx,
        cancel,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn finalize_metadata(
    client: HttpClient,
    metadata: Metadata,
    card: IndexCard,
    base: String,
    all_magnets: bool,
    skip_empty: bool,
    skip_images: bool,
    file_tx: mpsc::Sender<FileWriteRequest>,
    image_tx: mpsc::Sender<Metadata>,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) -> DetailOutcome {
    let (magnets, raw_magnet_count, max_size_mb) = match magnet_url(&base, &metadata) {
        Ok(url) => match client.get_text(&url, true, &cancel).await {
            Ok(body) => match parse_magnets_detailed(&body, all_magnets) {
                Some(parsed) => (parsed.links, parsed.total_found, parsed.max_size_mb),
                None => (Vec::new(), 0, 0.0),
            },
            Err(error) => {
                if !cancel.is_cancelled() {
                    log(
                        &tx,
                        LogLevel::Warn,
                        format!("磁力链接获取失败: {}: {error}", metadata.title),
                    );
                }
                (Vec::new(), 0, 0.0)
            }
        },
        Err(error) => {
            log(
                &tx,
                LogLevel::Warn,
                format!("磁力链接参数无效: {}: {error}", metadata.title),
            );
            (Vec::new(), 0, 0.0)
        }
    };
    if skip_empty && magnets.is_empty() {
        log(&tx, LogLevel::Info, format!("跳过无磁力: {}", metadata.title));
        return DetailOutcome::Skipped;
    }
    let mut hot_score = card.hot_hint + (raw_magnet_count as u32) * 12;
    if max_size_mb >= 6144.0
        || metadata
            .category
            .iter()
            .any(|c| c.eq_ignore_ascii_case("4k"))
    {
        hot_score += 10;
    }
    let title = metadata.title.clone();
    let film = FilmData {
        title: title.clone(),
        category: metadata.category.clone(),
        actress: metadata.actress.clone(),
        magnet_links: magnets,
        release_date: card.release_date,
        tags: card.tags,
        hot_score: Some(hot_score),
        ..FilmData::default()
    };
    let (reply_tx, reply_rx) = oneshot::channel();
    if file_tx
        .send(FileWriteRequest {
            film,
            reply: reply_tx,
        })
        .await
        .is_err()
    {
        return DetailOutcome::Failed;
    }
    match reply_rx.await {
        Ok(WriteReply::Saved) => {
            if !skip_images && !cancel.is_cancelled() {
                let _ = image_tx.send(metadata).await;
            }
            DetailOutcome::Saved(title)
        }
        Ok(WriteReply::Duplicate) => DetailOutcome::Skipped,
        Ok(WriteReply::Error) | Err(_) => DetailOutcome::Failed,
    }
}

async fn file_worker(
    mut rx: mpsc::Receiver<FileWriteRequest>,
    mut store: FilmStore,
    saved: Arc<AtomicU64>,
    tx: mpsc::UnboundedSender<EngineEvent>,
) {
    while let Some(request) = rx.recv().await {
        let reply = match store.upsert_and_flush(&request.film) {
            Ok(true) => {
                let total = saved.fetch_add(1, Ordering::Relaxed) + 1;
                let code = extract_film_code(&request.film.title);
                log(&tx, LogLevel::Info, format!("已抓取 {}", request.film.title));
                let _ = tx.send(EngineEvent::FilmSaved {
                    title: request.film.title.clone(),
                    code,
                    saved: total,
                });
                WriteReply::Saved
            }
            Ok(false) => {
                log(
                    &tx,
                    LogLevel::Info,
                    format!("跳过重复影片: {}", request.film.title),
                );
                WriteReply::Duplicate
            }
            Err(error) => {
                log(
                    &tx,
                    LogLevel::Error,
                    format!("写入影片失败: {}: {error}", request.film.title),
                );
                WriteReply::Error
            }
        };
        let _ = request.reply.send(reply);
    }
}

async fn image_worker(
    mut rx: mpsc::Receiver<Metadata>,
    client: HttpClient,
    image_concurrency: usize,
    output: std::path::PathBuf,
    base: String,
    tx: mpsc::UnboundedSender<EngineEvent>,
    cancel: CancellationToken,
) {
    let semaphore = Arc::new(Semaphore::new(image_concurrency.max(1)));
    let mut tasks = JoinSet::new();
    loop {
        let metadata = tokio::select! {
            _ = cancel.cancelled() => break,
            item = rx.recv() => match item {
                Some(metadata) => metadata,
                None => break,
            }
        };
        let Ok(permit) = semaphore.clone().acquire_owned().await else {
            break;
        };
        let client = client.clone_handle();
        let output = output.clone();
        let base = base.clone();
        let tx = tx.clone();
        let cancel = cancel.clone();
        tasks.spawn(async move {
            let _permit = permit;
            let url = image_url(&base, &metadata.img);
            let path = output.join(poster_filename(&metadata.title));
            let referer = referer_for(&base);
            match client.download(&url, &path, &referer, &cancel).await {
                Ok(true) => log(&tx, LogLevel::Info, format!("已下载封面: {}", metadata.title)),
                Ok(false) => log(&tx, LogLevel::Debug, format!("封面已存在: {}", metadata.title)),
                Err(error) => {
                    if !cancel.is_cancelled() {
                        log(
                            &tx,
                            LogLevel::Warn,
                            format!("封面下载失败: {}: {error}", metadata.title),
                        );
                    }
                }
            }
        });
    }
    while tasks.join_next().await.is_some() {}
}

#[allow(clippy::too_many_arguments)]
fn emit_progress(
    tx: &mpsc::UnboundedSender<EngineEvent>,
    started_at: Instant,
    saved: u64,
    target: u64,
    skipped: u64,
    failed: u64,
    in_flight: usize,
    page: u32,
    last_title: Option<String>,
    phase: &str,
) {
    let elapsed_secs = started_at.elapsed().as_secs();
    let eta_secs = if target > 0 && saved > 0 && saved < target && elapsed_secs > 0 {
        let remaining = target - saved;
        Some(((remaining as f64) * (elapsed_secs as f64) / (saved as f64)).ceil() as u64)
    } else if target > 0 && saved >= target {
        Some(0)
    } else {
        None
    };
    let _ = tx.send(EngineEvent::Progress(CrawlProgress {
        saved,
        target,
        skipped,
        failed,
        in_flight,
        page,
        elapsed_secs,
        eta_secs,
        last_title,
        phase: phase.to_string(),
    }));
}

fn emit_fail(tx: &mpsc::UnboundedSender<EngineEvent>, error: impl std::fmt::Display) -> Error {
    let message = error.to_string();
    let _ = tx.send(EngineEvent::Failed {
        message: message.clone(),
    });
    Error::message(message)
}

fn log(tx: &mpsc::UnboundedSender<EngineEvent>, level: LogLevel, message: impl Into<String>) {
    let _ = tx.send(EngineEvent::Log {
        level,
        message: message.into(),
    });
}
