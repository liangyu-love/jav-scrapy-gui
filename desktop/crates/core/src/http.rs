use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, Mutex};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::config::{origin_for, referer_for, CrawlOptions};
use crate::error::{Error, Result};
use crate::model::{EngineEvent, LogLevel, Metadata};

const USER_AGENTS: &[&str] = &[
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/121.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0",
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
];

static AGENT_INDEX: AtomicUsize = AtomicUsize::new(0);

pub struct HttpClient {
    client: reqwest::Client,
    cookie: String,
    referer: String,
    retry_count: u32,
    retry_delay_ms: u64,
    ajax_pace_ms: u64,
    cooldown_until: Arc<Mutex<Option<Instant>>>,
    next_ajax_at: Arc<Mutex<Option<Instant>>>,
    events: Option<mpsc::UnboundedSender<EngineEvent>>,
}

impl HttpClient {
    pub fn clone_handle(&self) -> Self {
        Self {
            client: self.client.clone(),
            cookie: self.cookie.clone(),
            referer: self.referer.clone(),
            retry_count: self.retry_count,
            retry_delay_ms: self.retry_delay_ms,
            ajax_pace_ms: self.ajax_pace_ms,
            cooldown_until: self.cooldown_until.clone(),
            next_ajax_at: self.next_ajax_at.clone(),
            events: self.events.clone(),
        }
    }

    pub fn with_events(mut self, tx: mpsc::UnboundedSender<EngineEvent>) -> Self {
        self.events = Some(tx);
        self
    }

    pub fn new(options: &CrawlOptions, extra_cookie: Option<String>) -> Result<Self> {
        let mut builder = reqwest::Client::builder()
            .cookie_store(true)
            .timeout(Duration::from_millis(options.timeout_ms))
            .connect_timeout(Duration::from_millis(options.timeout_ms.min(15_000).max(1)))
            .danger_accept_invalid_certs(!options.strict_ssl)
            .redirect(reqwest::redirect::Policy::limited(8))
            .user_agent(USER_AGENTS[0]);
        if let Some(proxy) = options.proxy.as_deref() {
            builder = builder.proxy(reqwest::Proxy::all(proxy).map_err(|error| {
                Error::message(format!("代理地址无效: {error}"))
            })?);
        }
        let cookie = merge_cookie(options.cookies.as_deref(), extra_cookie.as_deref());
        let ajax_pace_ms = if options.delay_secs <= 0.0 {
            0
        } else {
            (options.delay_secs * 350.0).clamp(450.0, 1_500.0) as u64
        };
        Ok(Self {
            client: builder.build()?,
            cookie,
            referer: referer_for(&options.base),
            retry_count: options.retry_count,
            retry_delay_ms: options.retry_delay_ms,
            ajax_pace_ms,
            cooldown_until: Arc::new(Mutex::new(None)),
            next_ajax_at: Arc::new(Mutex::new(None)),
            events: None,
        })
    }

    pub async fn get_text(&self, url: &str, ajax: bool, cancel: &CancellationToken) -> Result<String> {
        let bytes = self.request(url, ajax, false, cancel).await?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub async fn download(
        &self,
        url: &str,
        path: &Path,
        referer: &str,
        cancel: &CancellationToken,
    ) -> Result<bool> {
        if path.metadata().map(|meta| meta.len() > 0).unwrap_or(false) {
            return Ok(false);
        }
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let bytes = self.request_with_referer(url, referer, cancel).await?;
        if bytes.is_empty() {
            return Err(Error::message(format!("封面内容为空: {url}")));
        }
        let seq = AGENT_INDEX.fetch_add(1, Ordering::Relaxed);
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("poster.jpg");
        let tmp_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(format!(".{file_name}.tmp.{}.{seq}", std::process::id()));
        if let Err(error) = tokio::fs::write(&tmp_path, &bytes).await {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(error.into());
        }
        if let Err(rename_err) = tokio::fs::rename(&tmp_path, path).await {
            if path.exists() {
                let _ = tokio::fs::remove_file(path).await;
                if let Err(second_err) = tokio::fs::rename(&tmp_path, path).await {
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    return Err(second_err.into());
                }
            } else {
                let _ = tokio::fs::remove_file(&tmp_path).await;
                return Err(rename_err.into());
            }
        }
        Ok(true)
    }

    async fn request_with_referer(
        &self,
        url: &str,
        referer: &str,
        cancel: &CancellationToken,
    ) -> Result<Vec<u8>> {
        self.request_inner(url, false, referer, cancel).await
    }

    async fn request(
        &self,
        url: &str,
        ajax: bool,
        _unused: bool,
        cancel: &CancellationToken,
    ) -> Result<Vec<u8>> {
        self.request_inner(url, ajax, &self.referer, cancel).await
    }

    async fn request_inner(
        &self,
        url: &str,
        ajax: bool,
        referer: &str,
        cancel: &CancellationToken,
    ) -> Result<Vec<u8>> {
        url::Url::parse(url).map_err(|_| Error::message(format!("无效的 URL: {url}")))?;
        let mut attempt = 0u32;
        loop {
            if cancel.is_cancelled() {
                return Err(Error::message("任务已取消"));
            }
            self.wait_global_cooldown(cancel).await?;
            if ajax {
                self.pace_ajax(cancel).await?;
            }
            let agent = USER_AGENTS[AGENT_INDEX.fetch_add(1, Ordering::Relaxed) % USER_AGENTS.len()];
            let mut request = self
                .client
                .get(url)
                .header("user-agent", agent)
                .header("accept-language", "zh-CN,zh;q=0.9,en;q=0.8")
                .header("referer", referer)
                .header("cookie", &self.cookie);
            if ajax {
                request = request
                    .header("accept", "*/*")
                    .header("x-requested-with", "XMLHttpRequest")
                    .header("sec-fetch-dest", "empty")
                    .header("sec-fetch-mode", "cors")
                    .header("sec-fetch-site", "same-origin");
            } else {
                request = request
                    .header(
                        "accept",
                        "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
                    )
                    .header("sec-fetch-dest", "document")
                    .header("sec-fetch-mode", "navigate")
                    .header("upgrade-insecure-requests", "1");
            }
            let pending = request.send();
            let response = tokio::select! {
                _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
                response = pending => response,
            };
            match response {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        let bytes = tokio::select! {
                            _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
                            bytes = response.bytes() => bytes?,
                        };
                        return Ok(bytes.to_vec());
                    }
                    let code = status.as_u16();
                    let max_retries = if code == 429 {
                        self.retry_count.max(5)
                    } else {
                        self.retry_count
                    };
                    if attempt < max_retries && matches!(code, 403 | 429 | 500 | 502 | 503 | 504) {
                        let delay_ms = if code == 429 {
                            let header_wait = response
                                .headers()
                                .get("retry-after")
                                .and_then(|value| value.to_str().ok())
                                .and_then(|raw| raw.trim().parse::<u64>().ok())
                                .map(|secs| secs.clamp(1, 30) * 1000);
                            let base_429 = if self.retry_delay_ms >= 500 {
                                self.retry_delay_ms.saturating_mul(4).max(4_000)
                            } else {
                                self.retry_delay_ms.max(20)
                            };
                            let wait = header_wait
                                .unwrap_or_else(|| crate::config::backoff_ms(base_429, attempt));
                            self.record_global_cooldown(Duration::from_millis(wait)).await;
                            wait
                        } else {
                            crate::config::backoff_ms(self.retry_delay_ms, attempt)
                        };
                        self.emit_warn(format!(
                            "请求返回 {status}，等待 {:.1} 秒后进行第 {}/{max_retries} 次重试...",
                            delay_ms as f64 / 1000.0,
                            attempt + 1
                        ));
                        self.sleep_ms(delay_ms, cancel).await?;
                        attempt += 1;
                        continue;
                    }
                    return Err(Error::message(format!("请求失败 {status}: {url}")));
                }
                Err(error) if retryable(&error) && attempt < self.retry_count => {
                    let delay_ms = crate::config::backoff_ms(self.retry_delay_ms, attempt);
                    self.emit_warn(format!(
                        "网络请求波动，等待 {:.1} 秒后进行第 {}/{} 次重试...",
                        delay_ms as f64 / 1000.0,
                        attempt + 1,
                        self.retry_count
                    ));
                    self.sleep_ms(delay_ms, cancel).await?;
                    attempt += 1;
                    continue;
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    async fn wait_global_cooldown(&self, cancel: &CancellationToken) -> Result<()> {
        let target = *self.cooldown_until.lock().await;
        if let Some(until) = target {
            let now = Instant::now();
            if until > now {
                let wait = until - now;
                tokio::select! {
                    _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
                    _ = tokio::time::sleep(wait) => {}
                }
            }
        }
        Ok(())
    }

    async fn record_global_cooldown(&self, duration: Duration) {
        let until = Instant::now() + duration;
        let mut slot = self.cooldown_until.lock().await;
        if slot.map_or(true, |existing| until > existing) {
            *slot = Some(until);
        }
    }

    async fn pace_ajax(&self, cancel: &CancellationToken) -> Result<()> {
        if self.ajax_pace_ms == 0 {
            return Ok(());
        }
        let wait_until = {
            let mut slot = self.next_ajax_at.lock().await;
            let now = Instant::now();
            let scheduled = match *slot {
                Some(prev) if prev > now => prev,
                _ => now,
            };
            *slot = Some(scheduled + Duration::from_millis(self.ajax_pace_ms));
            scheduled
        };
        let now = Instant::now();
        if wait_until > now {
            tokio::select! {
                _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
                _ = tokio::time::sleep(wait_until - now) => {}
            }
        }
        Ok(())
    }

    async fn sleep_ms(&self, delay_ms: u64, cancel: &CancellationToken) -> Result<()> {
        let delay = Duration::from_millis(delay_ms);
        tokio::select! {
            _ = cancel.cancelled() => Err(Error::message("任务已取消")),
            _ = tokio::time::sleep(delay) => Ok(()),
        }
    }

    fn emit_warn(&self, message: String) {
        if let Some(tx) = &self.events {
            let _ = tx.send(EngineEvent::Log {
                level: LogLevel::Warn,
                message,
            });
        }
    }
}

pub fn magnet_url(base: &str, metadata: &Metadata) -> Result<String> {
    if !is_token(&metadata.gid) || !is_token(&metadata.uc) {
        return Err(Error::message("gid 或 uc 无效"));
    }
    if !is_safe_img(&metadata.img) {
        return Err(Error::message("图片路径无效"));
    }
    let floor = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.subsec_millis() % 1000 + 1)
        .unwrap_or(1);
    let img = metadata.img.replace(' ', "%20");
    Ok(format!(
        "{}/ajax/uncledatoolsbyajax.php?gid={}&lang=zh&img={}&uc={}&floor={floor}",
        origin_for(base),
        metadata.gid,
        img,
        metadata.uc
    ))
}

fn is_safe_img(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
        .unwrap_or(value);
    !rest.is_empty()
        && rest
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '_' | '.' | '-' | ':'))
}

pub fn image_url(base: &str, img: &str) -> String {
    if img.starts_with("http://") || img.starts_with("https://") {
        img.to_string()
    } else {
        format!("{}/{}", origin_for(base), img.trim_start_matches('/'))
    }
}

fn merge_cookie(manual: Option<&str>, extra: Option<&str>) -> String {
    if let Some(manual) = manual.filter(|value| !value.trim().is_empty()) {
        return manual.to_string();
    }
    let mut parts = vec!["existmag=mag".to_string()];
    if let Some(extra) = extra {
        for piece in extra.split(';') {
            let piece = piece.trim();
            if piece.is_empty() || piece.starts_with("existmag=") {
                continue;
            }
            parts.push(piece.to_string());
        }
    }
    parts.join("; ")
}

fn retryable(error: &reqwest::Error) -> bool {
    error.is_timeout() || error.is_connect() || error.is_request()
}

fn is_token(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|ch| ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_magnet_and_image_urls() {
        let metadata = Metadata {
            title: "t".into(),
            gid: "12".into(),
            uc: "3".into(),
            img: "/pics/a.jpg".into(),
            category: vec![],
            actress: vec![],
        };
        let url = magnet_url("https://example.test/page", &metadata).unwrap();
        assert!(url.starts_with("https://example.test/ajax/uncledatoolsbyajax.php?gid=12"));
        assert!(url.contains("img=/pics/a.jpg"));
        assert_eq!(
            image_url("https://example.test", "/pics/a.jpg"),
            "https://example.test/pics/a.jpg"
        );
        let full_img_meta = Metadata {
            title: "t".into(),
            gid: "12".into(),
            uc: "3".into(),
            img: "https://cdn.example.test/pics/a.jpg".into(),
            category: vec![],
            actress: vec![],
        };
        let full_url = magnet_url("https://example.test/page", &full_img_meta).unwrap();
        assert!(full_url.contains("img=https://cdn.example.test/pics/a.jpg"));
    }

    #[test]
    fn manual_cookie_replaces_the_default() {
        assert_eq!(merge_cookie(Some("a=b"), Some("c=d")), "a=b");
        assert_eq!(merge_cookie(None, Some("c=d")), "existmag=mag; c=d");
    }
}
