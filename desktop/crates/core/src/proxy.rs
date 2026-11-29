use std::process::Command;

pub fn detect_system_proxy() -> Option<String> {
    if cfg!(target_os = "macos") {
        let mac = Command::new("scutil")
            .arg("--proxy")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| parse_scutil_proxy(&String::from_utf8_lossy(&output.stdout)));
        return mac.or_else(proxy_from_env);
    }
    if cfg!(target_os = "windows") {
        return detect_windows_proxy().or_else(proxy_from_env);
    }
    proxy_from_env()
}

pub fn proxy_from_env() -> Option<String> {
    for key in ["https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY", "all_proxy", "ALL_PROXY"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim();
            if !value.is_empty() {
                return normalize_proxy(value);
            }
        }
    }
    None
}

pub fn parse_scutil_proxy(text: &str) -> Option<String> {
    let mut http_enable = false;
    let mut https_enable = false;
    let mut socks_enable = false;
    let mut http_host = None;
    let mut https_host = None;
    let mut socks_host = None;
    let mut http_port = None;
    let mut https_port = None;
    let mut socks_port = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = value_after(line, "HTTPEnable") {
            http_enable = value == "1";
        } else if let Some(value) = value_after(line, "HTTPSEnable") {
            https_enable = value == "1";
        } else if let Some(value) = value_after(line, "SOCKSEnable") {
            socks_enable = value == "1";
        } else if let Some(value) = value_after(line, "HTTPProxy") {
            http_host = Some(value);
        } else if let Some(value) = value_after(line, "HTTPSProxy") {
            https_host = Some(value);
        } else if let Some(value) = value_after(line, "SOCKSProxy") {
            socks_host = Some(value);
        } else if let Some(value) = value_after(line, "HTTPPort") {
            http_port = Some(value);
        } else if let Some(value) = value_after(line, "HTTPSPort") {
            https_port = Some(value);
        } else if let Some(value) = value_after(line, "SOCKSPort") {
            socks_port = Some(value);
        }
    }
    if https_enable {
        if let Some(host) = https_host {
            return Some(scheme_host_port("http", host, https_port));
        }
    }
    if http_enable {
        if let Some(host) = http_host {
            return Some(scheme_host_port("http", host, http_port));
        }
    }
    if socks_enable {
        if let Some(host) = socks_host {
            return Some(scheme_host_port("socks5", host, socks_port));
        }
    }
    None
}

fn detect_windows_proxy() -> Option<String> {
    let enable = reg_value("ProxyEnable")?;
    let server = reg_value("ProxyServer")?;
    parse_windows_proxy(&enable, &server)
}

fn reg_value(name: &str) -> Option<String> {
    let output = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
            "/v",
            name,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find(|line| line.contains(name))
        .and_then(|line| line.split_whitespace().last())
        .map(str::to_string)
}

pub fn parse_windows_proxy(enable: &str, server: &str) -> Option<String> {
    let enabled = enable == "0x1" || enable == "1" || enable.ends_with("0x1");
    if !enabled {
        return None;
    }
    if let Some(https) = server
        .split(';')
        .find_map(|part| part.trim().strip_prefix("https=").or_else(|| part.trim().strip_prefix("http=")))
    {
        return normalize_proxy(https);
    }
    normalize_proxy(server)
}

pub fn normalize_proxy(server: &str) -> Option<String> {
    let server = server.trim();
    if server.is_empty() {
        return None;
    }
    if server.contains("://") {
        return Some(server.to_string());
    }
    if server.contains(':') {
        return Some(format!("http://{server}"));
    }
    None
}

fn scheme_host_port(scheme: &str, host: &str, port: Option<&str>) -> String {
    match port {
        Some(port) if !port.is_empty() => format!("{scheme}://{host}:{port}"),
        _ => format!("{scheme}://{host}"),
    }
}

fn value_after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(key)?.trim();
    let rest = rest.strip_prefix(':')?.trim();
    Some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_macos_https_proxy_with_port() {
        let text = r#"
        HTTPEnable : 1
        HTTPProxy : 127.0.0.1
        HTTPPort : 7890
        HTTPSEnable : 1
        HTTPSProxy : 127.0.0.1
        HTTPSPort : 7891
        "#;
        assert_eq!(
            parse_scutil_proxy(text).as_deref(),
            Some("http://127.0.0.1:7891")
        );
        let socks = r#"
        HTTPEnable : 0
        SOCKSEnable : 1
        SOCKSProxy : 127.0.0.1
        SOCKSPort : 1080
        "#;
        assert_eq!(
            parse_scutil_proxy(socks).as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
    }

    #[test]
    fn reads_windows_and_plain_proxy_strings() {
        assert_eq!(
            parse_windows_proxy("0x1", "127.0.0.1:10809").as_deref(),
            Some("http://127.0.0.1:10809")
        );
        assert_eq!(
            parse_windows_proxy("0x1", "http=10.0.0.1:8080;https=10.0.0.2:8081").as_deref(),
            Some("http://10.0.0.1:8080")
        );
        assert_eq!(parse_windows_proxy("0x0", "127.0.0.1:1"), None);
        assert_eq!(
            normalize_proxy("socks5://127.0.0.1:1080").as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
    }
}
