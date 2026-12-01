use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::files::read_films;
use crate::model::{FilmData, MagnetLink, FILM_DATA_FILE};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gallery {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub output_dir: String,
    pub total: usize,
    pub items: Vec<GalleryItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryItem {
    pub id: String,
    pub title: String,
    pub code: String,
    pub code_prefix: String,
    pub category: Vec<String>,
    pub actress: Vec<String>,
    pub magnet_links: Vec<MagnetLink>,
    pub image_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    pub tags: Vec<String>,
    pub hot_score: u32,
    pub favorite: bool,
    pub watched: bool,
    pub downloaded: bool,
}

pub fn load_gallery(dir: &Path) -> Gallery {
    let output_dir = dir.display().to_string();
    let data_path = dir.join(FILM_DATA_FILE);
    if !data_path.exists() {
        return Gallery {
            ok: false,
            error: Some(format!("未找到结果文件: {}", data_path.display())),
            output_dir,
            total: 0,
            items: Vec::new(),
        };
    }
    match read_films(dir) {
        Ok(films) => {
            let images = image_files(dir);
            let items = films
                .into_iter()
                .enumerate()
                .map(|(index, film)| normalize_film(film, index, &images))
                .collect::<Vec<_>>();
            let total = items.len();
            Gallery {
                ok: true,
                error: None,
                output_dir,
                total,
                items,
            }
        }
        Err(error) => Gallery {
            ok: false,
            error: Some(error.to_string()),
            output_dir,
            total: 0,
            items: Vec::new(),
        },
    }
}

struct ImageFile {
    base: String,
    path: PathBuf,
}

fn image_files(dir: &Path) -> Vec<ImageFile> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("._") {
                return None;
            }
            let ext = Path::new(&name)
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp") {
                return None;
            }
            let base = Path::new(&name)
                .file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_default();
            Some(ImageFile {
                base,
                path: entry.path(),
            })
        })
        .collect()
}

fn normalize_film(film: FilmData, index: usize, images: &[ImageFile]) -> GalleryItem {
    let magnet_links: Vec<MagnetLink> = film
        .magnet_links
        .into_iter()
        .filter(|item| !item.link.trim().is_empty())
        .map(|item| MagnetLink {
            link: item.link.trim().to_string(),
            size: item.size.trim().to_string(),
        })
        .collect();
    let category: Vec<String> = film
        .category
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect();
    let actress: Vec<String> = film
        .actress
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect();
    let code = extract_code(&film.title, &magnet_links);
    let code_prefix = extract_code_prefix(&code);
    let image = find_image(&film.title, &code, images);
    let hot_score = film
        .hot_score
        .unwrap_or_else(|| estimate_hot_score(&magnet_links, &film.tags, &category));
    GalleryItem {
        id: format!("{index}-{}", if film.title.is_empty() { "untitled" } else { &film.title }),
        code,
        code_prefix,
        title: film.title,
        category,
        actress,
        magnet_links,
        image_path: image.map(|item| item.path.display().to_string()),
        release_date: film.release_date,
        tags: film.tags,
        hot_score,
        favorite: film.favorite,
        watched: film.watched,
        downloaded: film.downloaded,
    }
}

fn extract_code_prefix(code: &str) -> String {
    let prefix: String = code
        .chars()
        .take_while(|ch| ch.is_ascii_alphabetic())
        .collect();
    prefix.to_uppercase()
}

fn estimate_hot_score(magnets: &[MagnetLink], tags: &[String], categories: &[String]) -> u32 {
    let mut score = (magnets.len() as u32) * 12;
    if tags.iter().any(|t| t.contains("字幕")) {
        score += 30;
    }
    if tags.iter().any(|t| t.contains("高清") || t.eq_ignore_ascii_case("hd"))
        || categories.iter().any(|c| c.contains("高畫質") || c.contains("高清"))
    {
        score += 15;
    }
    if categories.iter().any(|c| c.eq_ignore_ascii_case("4k"))
        || magnets.iter().any(|m| m.size.contains("GB") && m.size.trim_end_matches("GB").parse::<f64>().unwrap_or(0.0) >= 6.0)
    {
        score += 10;
    }
    score
}

fn find_image<'a>(title: &str, code: &str, images: &'a [ImageFile]) -> Option<&'a ImageFile> {
    if title.is_empty() || images.is_empty() {
        return None;
    }
    let normalized = normalize_match(title);
    if let Some(exact) = images.iter().find(|image| normalize_match(&image.base) == normalized) {
        return Some(exact);
    }
    if !code.is_empty() {
        if let Some(by_code) = images
            .iter()
            .find(|image| image.base.to_uppercase().contains(&code.to_uppercase()))
        {
            return Some(by_code);
        }
    }
    let title_prefix: String = normalized.chars().take(30).collect();
    if let Some(by_contain) = images.iter().find(|image| {
        let image_key = normalize_match(&image.base);
        let image_prefix: String = image_key.chars().take(30).collect();
        image_key.contains(&title_prefix) || normalized.contains(&image_prefix)
    }) {
        return Some(by_contain);
    }
    let title_tokens = tokenize(title);
    let mut best = None;
    let mut best_score = 0.0;
    for image in images {
        let tokens = tokenize(&image.base);
        let overlap = title_tokens.iter().filter(|token| tokens.contains(token)).count();
        let score = if title_tokens.is_empty() {
            0.0
        } else {
            overlap as f64 / title_tokens.len() as f64
        };
        if score > best_score {
            best_score = score;
            best = Some(image);
        }
    }
    if best_score >= 0.35 {
        best
    } else {
        None
    }
}

fn normalize_match(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|ch| !ch.is_whitespace() && !matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect()
}

fn tokenize(value: &str) -> Vec<String> {
    value
        .to_lowercase()
        .replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|', '(', ')', '[', ']', '{', '}'], " ")
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '.' | '_' | '-'))
        .map(str::trim)
        .filter(|token| token.len() >= 2 && !matches!(*token, "jpg" | "jpeg" | "png"))
        .map(str::to_string)
        .collect()
}

pub fn extract_code(title: &str, magnets: &[MagnetLink]) -> String {
    let regex = regex::Regex::new(r"(?i)[A-Z]{2,10}-?\d{2,6}[A-Z]?").expect("code regex");
    if let Some(found) = regex.find(title) {
        return found.as_str().to_uppercase();
    }
    for magnet in magnets {
        let Some(dn) = magnet.link.split(['?', '&']).find_map(|part| part.strip_prefix("dn=")) else {
            continue;
        };
        let decoded = urlencoding_decode(dn);
        if let Some(found) = regex.find(&decoded) {
            return found.as_str().to_uppercase();
        }
    }
    String::new()
}

fn urlencoding_decode(value: &str) -> String {
    let mut out = Vec::new();
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let hex = &value[index + 1..index + 3];
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    index += 3;
                    continue;
                }
                out.push(bytes[index]);
            }
            b'+' => out.push(b' '),
            byte => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::write_film;
    use std::fs;

    #[test]
    fn loads_a_legacy_film_file_and_matches_a_poster() {
        let dir = tempfile::tempdir().unwrap();
        write_film(
            dir.path(),
            &FilmData {
                title: "ABC-123 标题".into(),
                magnet_links: vec![MagnetLink {
                    link: "magnet:?xt=urn:btih:AAA&dn=ABC-123".into(),
                    size: "1.00GB".into(),
                }],
                category: vec!["剧情".into()],
                actress: vec!["演员甲".into()],
                ..FilmData::default()
            },
        )
        .unwrap();
        fs::write(dir.path().join("ABC-123 标题.jpg"), b"img").unwrap();
        let gallery = load_gallery(dir.path());
        assert!(gallery.ok);
        assert_eq!(gallery.total, 1);
        assert_eq!(gallery.items[0].code, "ABC-123");
        assert!(gallery.items[0].image_path.as_ref().unwrap().ends_with(".jpg"));
    }

    #[test]
    fn missing_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let gallery = load_gallery(dir.path());
        assert!(!gallery.ok);
        assert!(gallery.error.unwrap().contains("filmData.json"));
    }

    #[test]
    fn handles_legacy_json_nulls_extra_fields_and_ignores_appledouble() {
        let dir = tempfile::tempdir().unwrap();
        let legacy = r#"[
            {
                "title": "SSIS-001 Legacy Entry",
                "magnet": "magnet:?xt=urn:btih:LEGACY&dn=SSIS-001",
                "magnetLinks": [
                    { "link": "magnet:?xt=urn:btih:LEGACY&dn=SSIS-001" },
                    { "link": "   ", "size": null }
                ],
                "category": null,
                "actress": ["Actor One", ""]
            }
        ]"#;
        fs::write(dir.path().join(FILM_DATA_FILE), legacy).unwrap();
        fs::write(dir.path().join("._SSIS-001 Legacy Entry.jpg"), b"sidecar").unwrap();
        fs::write(dir.path().join("SSIS-001 Legacy Entry.jpg"), b"real").unwrap();

        let gallery = load_gallery(dir.path());
        assert!(gallery.ok);
        assert_eq!(gallery.total, 1);
        let item = &gallery.items[0];
        assert_eq!(item.code, "SSIS-001");
        assert_eq!(item.magnet_links.len(), 1);
        assert_eq!(item.magnet_links[0].size, "");
        assert_eq!(item.actress, vec!["Actor One".to_string()]);
        assert!(item.category.is_empty());
        let poster = item.image_path.as_deref().unwrap();
        assert!(!poster.contains("._SSIS-001"));
        assert!(poster.ends_with("SSIS-001 Legacy Entry.jpg"));
    }
}
