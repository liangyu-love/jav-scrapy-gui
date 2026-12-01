use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DownloaderKind {
    #[default]
    Qbittorrent,
    Aria2,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DownloaderConfig {
    #[serde(default)]
    pub kind: DownloaderKind,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub save_path: String,
    #[serde(default)]
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushReport {
    pub pushed: usize,
    pub failed: usize,
    pub message: String,
}

fn build_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .cookie_store(true)
        .timeout(Duration::from_secs(15))
        .no_proxy()
        .build()
        .map_err(Error::from)
}

fn clean_base(raw: &str, kind: DownloaderKind) -> Result<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(Error::message("请先在下载器设置中填写服务地址"));
    }
    let mut parsed =
        url::Url::parse(trimmed).map_err(|_| Error::message(format!("下载器地址无效: {trimmed}")))?;
    if kind == DownloaderKind::Aria2 && (parsed.path().is_empty() || parsed.path() == "/") {
        parsed.set_path("/jsonrpc");
    }
    Ok(parsed.to_string().trim_end_matches('/').to_string())
}

pub async fn test_downloader(config: &DownloaderConfig) -> Result<String> {
    let base = clean_base(&config.url, config.kind)?;
    let client = build_client()?;
    match config.kind {
        DownloaderKind::Qbittorrent => {
            qb_login(&client, &base, config).await?;
            let origin = crate::config::origin_for(&base);
            let resp = client
                .get(format!("{base}/api/v2/app/version"))
                .header("origin", &origin)
                .header("referer", format!("{origin}/"))
                .send()
                .await?;
            if resp.status().as_u16() == 403 {
                return Err(Error::message(
                    "qBittorrent 需要鉴权 (HTTP 403)，请填写 WebUI 用户名和密码",
                ));
            }
            if !resp.status().is_success() {
                return Err(Error::message(format!(
                    "qBittorrent 响应异常: HTTP {}",
                    resp.status().as_u16()
                )));
            }
            let ver = resp.text().await.unwrap_or_default();
            Ok(format!("连接成功 · qBittorrent {}", ver.trim()))
        }
        DownloaderKind::Aria2 => {
            let mut params: Vec<serde_json::Value> = Vec::new();
            if !config.token.trim().is_empty() {
                params.push(serde_json::Value::String(format!(
                    "token:{}",
                    config.token.trim()
                )));
            }
            let body = serde_json::json!({
                "jsonrpc": "2.0",
                "id": "jav-studio-test",
                "method": "aria2.getVersion",
                "params": params
            });
            let resp = client
                .post(&base)
                .header("content-type", "application/json")
                .body(body.to_string())
                .send()
                .await?;
            if !resp.status().is_success() {
                return Err(Error::message(format!(
                    "Aria2 RPC 响应异常: HTTP {}",
                    resp.status().as_u16()
                )));
            }
            let text = resp.text().await?;
            let parsed: serde_json::Value = serde_json::from_str(&text)
                .map_err(|_| Error::message("Aria2 返回格式无效"))?;
            if let Some(err) = parsed.get("error") {
                return Err(Error::message(format!(
                    "Aria2 鉴权或调用失败: {}",
                    err.get("message")
                        .and_then(|v| v.as_str())
                        .unwrap_or("未知错误")
                )));
            }
            let ver = parsed
                .get("result")
                .and_then(|r| r.get("version"))
                .and_then(|v| v.as_str())
                .unwrap_or("OK");
            Ok(format!("连接成功 · Aria2 v{ver}"))
        }
    }
}

pub async fn push_magnets(config: &DownloaderConfig, magnets: &[String]) -> Result<PushReport> {
    let links: Vec<String> = magnets
        .iter()
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .collect();
    if links.is_empty() {
        return Err(Error::message("没有可推送的磁力链接"));
    }
    let base = clean_base(&config.url, config.kind)?;
    let client = build_client()?;

    match config.kind {
        DownloaderKind::Qbittorrent => {
            qb_login(&client, &base, config).await?;
            let boundary = "----JavStudioBoundary7f2a9c4e";
            let mut fields: Vec<(&str, String)> = vec![("urls", links.join("\n"))];
            if !config.save_path.trim().is_empty() {
                fields.push(("savepath", config.save_path.trim().to_string()));
            }
            if !config.category.trim().is_empty() {
                fields.push(("category", config.category.trim().to_string()));
            }
            let body = encode_multipart(boundary, &fields);
            let origin = crate::config::origin_for(&base);
            let resp = client
                .post(format!("{base}/api/v2/torrents/add"))
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .header("origin", &origin)
                .header("referer", format!("{origin}/"))
                .body(body)
                .send()
                .await?;
            if !resp.status().is_success() {
                return Err(Error::message(format!(
                    "qBittorrent 添加任务失败: HTTP {}",
                    resp.status().as_u16()
                )));
            }
            let text = resp.text().await.unwrap_or_default();
            if text.trim().eq_ignore_ascii_case("fails.") {
                return Err(Error::message("qBittorrent 拒绝了本次磁力任务"));
            }
            Ok(PushReport {
                pushed: links.len(),
                failed: 0,
                message: format!("已推送 {} 条磁力到 qBittorrent", links.len()),
            })
        }
        DownloaderKind::Aria2 => {
            let mut pushed = 0usize;
            let mut failed = 0usize;
            for (idx, link) in links.iter().enumerate() {
                let mut params: Vec<serde_json::Value> = Vec::new();
                if !config.token.trim().is_empty() {
                    params.push(serde_json::Value::String(format!(
                        "token:{}",
                        config.token.trim()
                    )));
                }
                params.push(serde_json::json!([link]));
                if !config.save_path.trim().is_empty() {
                    params.push(serde_json::json!({ "dir": config.save_path.trim() }));
                }
                let payload = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": format!("jav-studio-add-{idx}"),
                    "method": "aria2.addUri",
                    "params": params
                });
                let resp = client
                    .post(&base)
                    .header("content-type", "application/json")
                    .body(payload.to_string())
                    .send()
                    .await;
                match resp {
                    Ok(response) if response.status().is_success() => {
                        let text = response.text().await.unwrap_or_default();
                        let ok = serde_json::from_str::<serde_json::Value>(&text)
                            .map(|val| val.get("error").is_none())
                            .unwrap_or(false);
                        if ok {
                            pushed += 1;
                        } else {
                            failed += 1;
                        }
                    }
                    _ => failed += 1,
                }
            }
            if pushed == 0 {
                return Err(Error::message("推送到 Aria2 失败，请检查 RPC 地址与密钥"));
            }
            Ok(PushReport {
                pushed,
                failed,
                message: if failed > 0 {
                    format!("已推送 {pushed} 条到 Aria2（失败 {failed} 条）")
                } else {
                    format!("已推送 {pushed} 条磁力到 Aria2")
                },
            })
        }
    }
}

async fn qb_login(client: &reqwest::Client, base: &str, config: &DownloaderConfig) -> Result<()> {
    if config.username.trim().is_empty() && config.password.is_empty() {
        return Ok(());
    }
    let body = format!(
        "username={}&password={}",
        url_encode_form(config.username.trim()),
        url_encode_form(&config.password)
    );
    let origin = crate::config::origin_for(base);
    let resp = client
        .post(format!("{base}/api/v2/auth/login"))
        .header("content-type", "application/x-www-form-urlencoded")
        .header("origin", &origin)
        .header("referer", format!("{origin}/"))
        .body(body)
        .send()
        .await?;
    if !resp.status().is_success() {
        return Err(Error::message(format!(
            "qBittorrent 登录失败: HTTP {}",
            resp.status().as_u16()
        )));
    }
    let text = resp.text().await.unwrap_or_default();
    if !text.trim().eq_ignore_ascii_case("ok.") {
        return Err(Error::message("qBittorrent 用户名或密码错误"));
    }
    Ok(())
}

fn encode_multipart(boundary: &str, fields: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (name, value) in fields {
        out.push_str(&format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        ));
    }
    out.push_str(&format!("--{boundary}--\r\n"));
    out
}

fn url_encode_form(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn mock_rpc_server(
        handler: impl Fn(String) -> (u16, String, String) + Send + Sync + 'static,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handler = std::sync::Arc::new(handler);
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let handler = handler.clone();
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 8192];
                    let n = stream.read(&mut buf).await.unwrap_or(0);
                    let raw = String::from_utf8_lossy(&buf[..n]).to_string();
                    let (status, extra_headers, body) = handler(raw);
                    let head = format!(
                        "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\n{extra_headers}Connection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(body.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn pushes_to_qbittorrent_with_login() {
        let url = mock_rpc_server(|req| {
            if req.starts_with("POST /api/v2/auth/login") {
                return (200, "Set-Cookie: SID=test123; Path=/\r\n".into(), "Ok.".into());
            }
            if req.starts_with("GET /api/v2/app/version") {
                return (200, String::new(), "v5.0.0".into());
            }
            if req.starts_with("POST /api/v2/torrents/add") && req.contains("magnet:?xt=urn:btih:111")
            {
                return (200, String::new(), "Ok.".into());
            }
            (400, String::new(), "Fails.".into())
        })
        .await;

        let cfg = DownloaderConfig {
            kind: DownloaderKind::Qbittorrent,
            url,
            username: "admin".into(),
            password: "secret".into(),
            category: "jav".into(),
            ..DownloaderConfig::default()
        };
        let ver = test_downloader(&cfg).await.unwrap();
        assert!(ver.contains("v5.0.0"));
        let rep = push_magnets(&cfg, &["magnet:?xt=urn:btih:111".into()])
            .await
            .unwrap();
        assert_eq!(rep.pushed, 1);
    }

    #[tokio::test]
    async fn pushes_to_aria2_json_rpc() {
        let url = mock_rpc_server(|req| {
            if req.starts_with("POST /jsonrpc") && req.contains("aria2.getVersion") {
                return (
                    200,
                    "Content-Type: application/json\r\n".into(),
                    r#"{"jsonrpc":"2.0","id":"1","result":{"version":"1.37.0"}}"#.into(),
                );
            }
            if req.starts_with("POST /jsonrpc")
                && req.contains("aria2.addUri")
                && req.contains("token:mysec")
            {
                return (
                    200,
                    "Content-Type: application/json\r\n".into(),
                    r#"{"jsonrpc":"2.0","id":"1","result":"gid001"}"#.into(),
                );
            }
            (
                200,
                "Content-Type: application/json\r\n".into(),
                r#"{"jsonrpc":"2.0","id":"1","error":{"code":1,"message":"bad"}}"#.into(),
            )
        })
        .await;

        let cfg = DownloaderConfig {
            kind: DownloaderKind::Aria2,
            url, // bare host URL without /jsonrpc should auto-append /jsonrpc
            token: "mysec".into(),
            save_path: "/downloads".into(),
            ..DownloaderConfig::default()
        };
        let ver = test_downloader(&cfg).await.unwrap();
        assert!(ver.contains("1.37.0"));
        let rep = push_magnets(&cfg, &["magnet:?xt=urn:btih:222".into()])
            .await
            .unwrap();
        assert_eq!(rep.pushed, 1);
    }
}
