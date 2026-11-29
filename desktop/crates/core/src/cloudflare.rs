use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;

use crate::error::{Error, Result};

static NEXT_CDP_ID: AtomicU64 = AtomicU64::new(1);

pub fn browser_missing_message() -> String {
    "未找到 Chrome 或 Chromium，无法启用 Cloudflare 绕过".into()
}

pub fn find_browser() -> Option<PathBuf> {
    if let Ok(override_path) = std::env::var("JAV_CHROME_PATH") {
        let trimmed = override_path.trim();
        if trimmed.is_empty() {
            return None;
        }
        let path = PathBuf::from(trimmed);
        return path.exists().then_some(path);
    }
    candidates().into_iter().find(|path| path.exists())
}

fn candidates() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        vec![
            PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
            PathBuf::from("/Applications/Chromium.app/Contents/MacOS/Chromium"),
            PathBuf::from("/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"),
            PathBuf::from("/Applications/Brave Browser.app/Contents/MacOS/Brave Browser"),
        ]
    } else if cfg!(target_os = "windows") {
        let mut paths = vec![
            PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            PathBuf::from(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
            PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
        ];
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            paths.push(
                PathBuf::from(local_app_data)
                    .join("Google")
                    .join("Chrome")
                    .join("Application")
                    .join("chrome.exe"),
            );
        }
        paths
    } else {
        vec![
            PathBuf::from("/usr/bin/google-chrome"),
            PathBuf::from("/usr/bin/google-chrome-stable"),
            PathBuf::from("/usr/bin/chromium"),
            PathBuf::from("/usr/bin/chromium-browser"),
            PathBuf::from("/snap/bin/chromium"),
        ]
    }
}

pub async fn collect_cookies(
    browser: &Path,
    page_url: &str,
    proxy: Option<&str>,
    cancel: &CancellationToken,
) -> Result<String> {
    if cancel.is_cancelled() {
        return Err(Error::message("任务已取消"));
    }
    let data_dir = std::env::temp_dir().join(format!(
        "jav-scrapy-cf-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0)
    ));
    tokio::fs::create_dir_all(&data_dir).await?;
    let mut command = tokio::process::Command::new(browser);
    command
        .arg("--headless=new")
        .arg("--disable-gpu")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg(format!("--user-data-dir={}", data_dir.display()))
        .arg("--remote-debugging-port=0")
        .arg("about:blank")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    if let Some(proxy) = proxy {
        command.arg(format!("--proxy-server={proxy}"));
    }
    let mut child = command.spawn().map_err(|error| {
        Error::message(format!("启动浏览器失败: {error}"))
    })?;
    let result = tokio::select! {
        _ = cancel.cancelled() => Err(Error::message("任务已取消")),
        res = async {
            let port = wait_for_port(&data_dir, cancel).await?;
            drive(&port, page_url, cancel).await
        } => res,
    };
    let _ = child.kill().await;
    let _ = tokio::fs::remove_dir_all(&data_dir).await;
    result
}

async fn wait_for_port(data_dir: &Path, cancel: &CancellationToken) -> Result<String> {
    let marker = data_dir.join("DevToolsActivePort");
    for _ in 0..40 {
        if cancel.is_cancelled() {
            return Err(Error::message("任务已取消"));
        }
        if let Ok(raw) = tokio::fs::read_to_string(&marker).await {
            if let Some(port) = raw.lines().next() {
                let port = port.trim();
                if !port.is_empty() {
                    return Ok(port.to_string());
                }
            }
        }
        tokio::select! {
            _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
            _ = tokio::time::sleep(Duration::from_millis(250)) => {}
        }
    }
    Err(Error::message("浏览器调试端口没有就绪"))
}

async fn drive(port: &str, page_url: &str, cancel: &CancellationToken) -> Result<String> {
    let local = reqwest::Client::builder().no_proxy().build()?;
    let list: Value = local
        .get(format!("http://127.0.0.1:{port}/json/list"))
        .send()
        .await?
        .json()
        .await?;
    let websocket = list
        .as_array()
        .and_then(|items| {
            items.iter().find_map(|item| {
                item.get("webSocketDebuggerUrl")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
        })
        .ok_or_else(|| Error::message("浏览器没有返回调试页面"))?;
    let (mut socket, _) = tokio_tungstenite::connect_async(&websocket)
        .await
        .map_err(|error| Error::message(format!("连接浏览器失败: {error}")))?;
    let host = url::Url::parse(page_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_default();
    for (name, value) in [
        ("age_verified", "true"),
        ("adult_verified", "true"),
        ("javbus_age", "1"),
        ("existmag", "mag"),
    ] {
        call(
            &mut socket,
            "Network.setCookie",
            json!({ "name": name, "value": value, "domain": host, "path": "/" }),
            cancel,
        )
        .await?;
    }
    call(&mut socket, "Page.enable", json!({}), cancel).await?;
    call(
        &mut socket,
        "Page.navigate",
        json!({ "url": page_url }),
        cancel,
    )
    .await?;
    tokio::select! {
        _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
        _ = tokio::time::sleep(Duration::from_secs(3)) => {}
    }
    let click = r#"(() => {
        const nodes = Array.from(document.querySelectorAll('button, a, input'));
        const hit = nodes.find((node) => /18|yes|confirm|确认|我已满/.test((node.innerText || node.value || '')));
        if (hit) hit.click();
        return document.cookie;
    })()"#;
    call(
        &mut socket,
        "Runtime.evaluate",
        json!({ "expression": click, "returnByValue": true }),
        cancel,
    )
    .await?;
    tokio::select! {
        _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
        _ = tokio::time::sleep(Duration::from_secs(1)) => {}
    }
    let cookies = call(
        &mut socket,
        "Network.getCookies",
        json!({ "urls": [page_url] }),
        cancel,
    )
    .await?;
    let header = cookies
        .pointer("/result/cookies")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let name = item.get("name")?.as_str()?;
                    let value = item.get("value")?.as_str()?;
                    Some(format!("{name}={value}"))
                })
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default();
    if header.is_empty() {
        return Err(Error::message("浏览器没有返回 Cookie"));
    }
    Ok(header)
}

async fn call<S>(
    socket: &mut S,
    method: &str,
    params: Value,
    cancel: &CancellationToken,
) -> Result<Value>
where
    S: SinkExt<Message, Error = tokio_tungstenite::tungstenite::Error>
        + StreamExt<Item = std::result::Result<Message, tokio_tungstenite::tungstenite::Error>>
        + Unpin,
{
    let id = NEXT_CDP_ID.fetch_add(1, Ordering::Relaxed);
    let payload = json!({ "id": id, "method": method, "params": params });
    socket
        .send(Message::Text(payload.to_string().into()))
        .await
        .map_err(|error| Error::message(format!("发送浏览器命令失败: {error}")))?;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return Err(Error::message(format!("浏览器命令超时: {method}")));
        }
        let message = tokio::select! {
            _ = cancel.cancelled() => return Err(Error::message("任务已取消")),
            msg = tokio::time::timeout(remaining, socket.next()) => {
                msg.map_err(|_| Error::message(format!("浏览器命令超时: {method}")))?
                    .ok_or_else(|| Error::message("浏览器连接已关闭"))?
                    .map_err(|error| Error::message(format!("读取浏览器消息失败: {error}")))?
            }
        };
        let Message::Text(text) = message else {
            continue;
        };
        let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if value.get("id").and_then(Value::as_u64) == Some(id) {
            if let Some(error) = value.get("error") {
                return Err(Error::message(format!("浏览器命令失败: {error}")));
            }
            return Ok(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_browser_message_names_chrome() {
        let message = browser_missing_message();
        assert!(message.contains("Chrome"));
        assert!(message.contains("Chromium"));
    }

    #[test]
    fn find_browser_does_not_panic() {
        let _ = find_browser();
    }
}
