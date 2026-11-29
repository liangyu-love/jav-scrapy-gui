use std::fs;
use std::path::{Path, PathBuf};

use crate::config::ensure_dir;
use crate::error::{Error, Result};
use crate::model::{FilmData, FILM_DATA_FILE};

pub fn film_data_path(output: &Path) -> PathBuf {
    output.join(FILM_DATA_FILE)
}

pub fn read_films(output: &Path) -> Result<Vec<FilmData>> {
    let path = film_data_path(output);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    match serde_json::from_str::<Vec<FilmData>>(&raw) {
        Ok(films) => Ok(films),
        Err(_) => {
            let one: FilmData = serde_json::from_str(&raw)?;
            Ok(vec![one])
        }
    }
}

pub fn write_film(output: &Path, film: &FilmData) -> Result<bool> {
    ensure_dir(output).map_err(|error| Error::message(error.to_string()))?;
    let mut films = read_films(output).unwrap_or_default();
    let duplicate = find_duplicate(&films, film);
    let changed = if let Some(index) = duplicate {
        if should_replace(&films[index], film) {
            films[index] = film.clone();
            true
        } else {
            false
        }
    } else {
        films.push(film.clone());
        true
    };
    if changed {
        let path = film_data_path(output);
        let json = serde_json::to_string_pretty(&films)?;
        fs::write(path, json)?;
    }
    Ok(changed)
}

pub fn sort_films_by_hot(output: &Path) -> Result<()> {
    let mut films = read_films(output)?;
    if films.len() <= 1 {
        return Ok(());
    }
    films.sort_by(|left, right| {
        let right_score = right.hot_score.unwrap_or(0);
        let left_score = left.hot_score.unwrap_or(0);
        right_score
            .cmp(&left_score)
            .then_with(|| right.magnet_links.len().cmp(&left.magnet_links.len()))
    });
    let path = film_data_path(output);
    let json = serde_json::to_string_pretty(&films)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn poster_filename(title: &str) -> String {
    let mut cleaned = String::new();
    for ch in title.chars() {
        if matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || ch.is_control() {
            cleaned.push('_');
        } else {
            cleaned.push(ch);
        }
    }
    let trimmed = cleaned.trim().trim_matches('.').trim();
    let shortened: String = trimmed.chars().take(120).collect();
    let base = if shortened.is_empty() {
        "untitled".to_string()
    } else {
        shortened
    };
    format!("{base}.jpg")
}

fn find_duplicate(films: &[FilmData], film: &FilmData) -> Option<usize> {
    if let Some(index) = films.iter().position(|item| item.title == film.title) {
        return Some(index);
    }
    if let Some(code) = film_code(&film.title) {
        if let Some(index) = films.iter().position(|item| film_code(&item.title) == Some(code.clone())) {
            return Some(index);
        }
    }
    if !film.magnet_links.is_empty() {
        let incoming = magnet_key(film);
        if let Some(index) = films.iter().position(|item| {
            !item.magnet_links.is_empty() && magnet_key(item) == incoming
        }) {
            return Some(index);
        }
    }
    let normalized = normalize_title(&film.title);
    if normalized.chars().count() > 10 {
        return films.iter().position(|item| {
            let existing = normalize_title(&item.title);
            existing.chars().count() > 10
                && (existing == normalized
                    || existing.contains(&normalized)
                    || normalized.contains(&existing))
        });
    }
    None
}

fn should_replace(existing: &FilmData, incoming: &FilmData) -> bool {
    let new_magnets = magnet_key(incoming);
    let old_magnets = magnet_key(existing);
    if !new_magnets.is_empty() && new_magnets != old_magnets {
        return true;
    }
    if incoming.actress.len() > existing.actress.len() {
        return true;
    }
    if incoming.category.len() > existing.category.len() {
        return true;
    }
    incoming.title.chars().count() > existing.title.chars().count() + 5
}

fn magnet_key(film: &FilmData) -> String {
    let mut links: Vec<&str> = film.magnet_links.iter().map(|item| item.link.as_str()).collect();
    links.sort_unstable();
    links.join("|")
}

fn film_code(title: &str) -> Option<String> {
    let regex = regex::Regex::new(r"(?i)^([A-Z]+-?\d+[A-Z]*)").ok()?;
    regex
        .captures(title.trim())
        .and_then(|caps| caps.get(1))
        .map(|value| value.as_str().to_uppercase())
}

fn normalize_title(title: &str) -> String {
    let mut out = String::new();
    for ch in title.chars() {
        if ch.is_alphanumeric() || ch.is_whitespace() || ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MagnetLink;

    #[test]
    fn sanitizes_poster_names() {
        assert_eq!(poster_filename(r#"A/B:C*?.jpg"#), "A_B_C__.jpg.jpg");
        assert_eq!(poster_filename("   "), "untitled.jpg");
    }

    #[test]
    fn appends_and_updates_film_data_json() {
        let dir = tempfile::tempdir().unwrap();
        let first = FilmData {
            title: "ABC-123 短".into(),
            magnet_links: vec![MagnetLink {
                link: "magnet:?xt=urn:btih:AAA&dn=a".into(),
                size: "1.00GB".into(),
            }],
            category: vec!["剧情".into()],
            actress: vec![],
            release_date: None,
            tags: vec![],
            hot_score: None,
        };
        assert!(write_film(dir.path(), &first).unwrap());
        let richer = FilmData {
            title: "ABC-123 更完整的标题".into(),
            magnet_links: first.magnet_links.clone(),
            category: vec!["剧情".into(), "单体".into()],
            actress: vec!["演员甲".into()],
            release_date: None,
            tags: vec![],
            hot_score: None,
        };
        assert!(write_film(dir.path(), &richer).unwrap());
        let films = read_films(dir.path()).unwrap();
        assert_eq!(films.len(), 1);
        assert_eq!(films[0].actress, vec!["演员甲".to_string()]);
        assert!(write_film(dir.path(), &richer).unwrap() == false);
    }
}
