use std::fs;

use crate::config::{antiblock_path, normalize_base};
use crate::error::Result;
use crate::parser::extract_anti_block_urls;

pub fn load_anti_block_urls() -> Vec<String> {
    let path = antiblock_path();
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&raw)
        .unwrap_or_default()
        .into_iter()
        .map(|url| normalize_base(&url))
        .filter(|url| !url.is_empty())
        .collect()
}

pub fn merge_anti_block_urls(found: &[String]) -> Result<usize> {
    let path = antiblock_path();
    let mut existing = load_anti_block_urls();
    let before = existing.len();
    for url in found {
        let url = normalize_base(url);
        if !url.is_empty() && !existing.iter().any(|item| item == &url) {
            existing.push(url);
        }
    }
    if existing.len() != before || (before == 0 && !existing.is_empty()) {
        let json = serde_json::to_string_pretty(&existing)?;
        fs::write(path, json)?;
    }
    Ok(existing.len())
}

pub fn urls_from_html(html: &str) -> Vec<String> {
    extract_anti_block_urls(html)
        .into_iter()
        .map(|url| normalize_base(&url))
        .filter(|url| !url.is_empty())
        .collect()
}
