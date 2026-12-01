use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

use regex::Regex;

use crate::config::ensure_dir;
use crate::error::{Error, Result};
use crate::model::{FilmData, FILM_DATA_FILE};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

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

/// Write JSON atomically via a temporary sibling file and rename so partial writes
/// never corrupt `filmData.json` on crash or interruption.
pub fn atomic_write_json(path: &Path, json: &str) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    ensure_dir(parent).map_err(|error| Error::message(error.to_string()))?;
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(FILM_DATA_FILE);
    let tmp_path = parent.join(format!(".{file_name}.tmp.{pid}.{seq}"));

    let write_res = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(json.as_bytes())?;
        let _ = file.sync_all();
        Ok(())
    })();

    if let Err(error) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(error.into());
    }

    if let Err(rename_err) = fs::rename(&tmp_path, path) {
        // Fallback for filesystems (e.g., Windows rename over existing file) where rename cannot replace directly.
        if path.exists() {
            let _ = fs::remove_file(path);
            if let Err(second_err) = fs::rename(&tmp_path, path) {
                let _ = fs::remove_file(&tmp_path);
                return Err(second_err.into());
            }
        } else {
            let _ = fs::remove_file(&tmp_path);
            return Err(rename_err.into());
        }
    }
    Ok(())
}

/// In-memory film catalog backed by atomic `filmData.json` persistence.
/// Avoids re-reading the entire JSON file on every saved film.
pub struct FilmStore {
    output: PathBuf,
    films: Vec<FilmData>,
    codes: HashSet<String>,
    titles: HashSet<String>,
}

impl FilmStore {
    pub fn open(output: PathBuf) -> Self {
        let films = read_films(&output).unwrap_or_default();
        let mut codes = HashSet::with_capacity(films.len());
        let mut titles = HashSet::with_capacity(films.len());
        for film in &films {
            if let Some(code) = extract_film_code(&film.title) {
                codes.insert(code);
            }
            let trimmed = film.title.trim();
            if !trimmed.is_empty() {
                titles.insert(trimmed.to_string());
            }
        }
        Self {
            output,
            films,
            codes,
            titles,
        }
    }

    pub fn len(&self) -> usize {
        self.films.len()
    }

    pub fn is_empty(&self) -> bool {
        self.films.is_empty()
    }

    pub fn existing_codes(&self) -> HashSet<String> {
        self.codes.clone()
    }

    pub fn existing_titles(&self) -> HashSet<String> {
        self.titles.clone()
    }

    pub fn upsert_and_flush(&mut self, film: &FilmData) -> Result<bool> {
        let duplicate = find_duplicate(&self.films, film);
        let changed = if let Some(index) = duplicate {
            if should_replace(&self.films[index], film) {
                let mut merged = film.clone();
                // Preserve user-managed flags when re-crawling updates metadata.
                merged.favorite |= self.films[index].favorite;
                merged.watched |= self.films[index].watched;
                merged.downloaded |= self.films[index].downloaded;
                self.films[index] = merged;
                true
            } else {
                false
            }
        } else {
            self.films.push(film.clone());
            true
        };
        if changed {
            if let Some(code) = extract_film_code(&film.title) {
                self.codes.insert(code);
            }
            let trimmed = film.title.trim();
            if !trimmed.is_empty() {
                self.titles.insert(trimmed.to_string());
            }
            self.flush()?;
        }
        Ok(changed)
    }

    pub fn update_flags(
        &mut self,
        title: &str,
        favorite: Option<bool>,
        watched: Option<bool>,
        downloaded: Option<bool>,
    ) -> Result<bool> {
        let Some(film) = self.films.iter_mut().find(|item| item.title == title) else {
            return Ok(false);
        };
        if let Some(val) = favorite {
            film.favorite = val;
        }
        if let Some(val) = watched {
            film.watched = val;
        }
        if let Some(val) = downloaded {
            film.downloaded = val;
        }
        self.flush()?;
        Ok(true)
    }

    pub fn delete_by_titles(
        &mut self,
        titles: &[String],
        delete_posters: bool,
    ) -> Result<usize> {
        let target_set: HashSet<&str> = titles.iter().map(String::as_str).collect();
        if target_set.is_empty() {
            return Ok(0);
        }
        let mut removed = Vec::new();
        self.films.retain(|item| {
            if target_set.contains(item.title.as_str()) {
                removed.push(item.title.clone());
                false
            } else {
                true
            }
        });
        if removed.is_empty() {
            return Ok(0);
        }
        self.flush()?;
        if delete_posters {
            for title in &removed {
                let poster_path = self.output.join(poster_filename(title));
                let _ = fs::remove_file(&poster_path);
                if let Some(code) = extract_film_code(title) {
                    for ext in ["jpg", "jpeg", "png", "webp"] {
                        let _ = fs::remove_file(self.output.join(format!("{code}.{ext}")));
                        let _ = fs::remove_file(
                            self.output.join(format!("{}.{ext}", code.to_lowercase())),
                        );
                    }
                }
            }
        }
        Ok(removed.len())
    }

    pub fn sort_by_hot_and_flush(&mut self) -> Result<()> {
        if self.films.len() <= 1 {
            return Ok(());
        }
        self.films.sort_by(|left, right| {
            let right_score = right.hot_score.unwrap_or(0);
            let left_score = left.hot_score.unwrap_or(0);
            right_score
                .cmp(&left_score)
                .then_with(|| right.magnet_links.len().cmp(&left.magnet_links.len()))
        });
        self.flush()
    }

    pub fn flush(&self) -> Result<()> {
        ensure_dir(&self.output).map_err(|error| Error::message(error.to_string()))?;
        let path = film_data_path(&self.output);
        let json = serde_json::to_string_pretty(&self.films)?;
        atomic_write_json(&path, &json)
    }
}

pub fn write_film(output: &Path, film: &FilmData) -> Result<bool> {
    let mut store = FilmStore::open(output.to_path_buf());
    store.upsert_and_flush(film)
}

pub fn sort_films_by_hot(output: &Path) -> Result<()> {
    let mut store = FilmStore::open(output.to_path_buf());
    store.sort_by_hot_and_flush()
}

pub fn update_film_flags(
    output: &Path,
    title: &str,
    favorite: Option<bool>,
    watched: Option<bool>,
    downloaded: Option<bool>,
) -> Result<bool> {
    let mut store = FilmStore::open(output.to_path_buf());
    store.update_flags(title, favorite, watched, downloaded)
}

pub fn delete_films(output: &Path, titles: &[String], delete_posters: bool) -> Result<usize> {
    let mut store = FilmStore::open(output.to_path_buf());
    store.delete_by_titles(titles, delete_posters)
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

pub fn extract_film_code(title: &str) -> Option<String> {
    static CODE_RE: OnceLock<Regex> = OnceLock::new();
    let regex = CODE_RE.get_or_init(|| {
        Regex::new(
            r"(?i)^([A-Z0-9]*\d[A-Z0-9]*(?:-[A-Z0-9]+)+|[A-Z]{2,8}(?:-[A-Z0-9]+)*-\d+[A-Z0-9]*|[A-Z]{2,6}\d{2,5}[A-Z]?)",
        )
        .expect("code regex")
    });
    regex
        .captures(title.trim())
        .and_then(|caps| caps.get(1))
        .map(|value| value.as_str().to_uppercase())
}

pub fn extract_code_from_url(url: &str) -> Option<String> {
    let path = url::Url::parse(url)
        .ok()
        .map(|parsed| parsed.path().to_string())
        .unwrap_or_else(|| url.to_string());
    let segment = path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    extract_film_code(segment)
}

fn find_duplicate(films: &[FilmData], film: &FilmData) -> Option<usize> {
    if let Some(index) = films.iter().position(|item| item.title == film.title) {
        return Some(index);
    }
    if let Some(code) = extract_film_code(&film.title) {
        if let Some(index) = films
            .iter()
            .position(|item| extract_film_code(&item.title).as_deref() == Some(code.as_str()))
        {
            return Some(index);
        }
    }
    if !film.magnet_links.is_empty() {
        let incoming = magnet_key(film);
        if let Some(index) = films
            .iter()
            .position(|item| !item.magnet_links.is_empty() && magnet_key(item) == incoming)
        {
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
    if incoming.release_date.is_some() && existing.release_date.is_none() {
        return true;
    }
    if incoming.tags.len() > existing.tags.len() {
        return true;
    }
    if incoming.hot_score.is_some() && existing.hot_score.is_none() {
        return true;
    }
    incoming.title.chars().count() > existing.title.chars().count() + 5
}

fn magnet_key(film: &FilmData) -> String {
    let mut links: Vec<&str> = film
        .magnet_links
        .iter()
        .map(|item| item.link.as_str())
        .collect();
    links.sort_unstable();
    links.join("|")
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
    fn extracts_codes_from_titles_and_urls() {
        assert_eq!(extract_film_code("SSIS-001 示例标题"), Some("SSIS-001".into()));
        assert_eq!(
            extract_film_code("fc2-ppv-123456 标题"),
            Some("FC2-PPV-123456".into())
        );
        assert_eq!(
            extract_film_code("010124-001 无码标题"),
            Some("010124-001".into())
        );
        assert_eq!(
            extract_code_from_url("https://www.busjav.casa/MIDE-949"),
            Some("MIDE-949".into())
        );
        assert_eq!(extract_code_from_url("https://www.busjav.casa/star/rwt"), None);
        assert_eq!(extract_code_from_url("https://www.busjav.casa/genre/foo-bar"), None);
    }

    #[test]
    fn appends_and_updates_film_data_json_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let first = FilmData {
            title: "ABC-123 短".into(),
            magnet_links: vec![MagnetLink {
                link: "magnet:?xt=urn:btih:AAA&dn=a".into(),
                size: "1.00GB".into(),
            }],
            category: vec!["剧情".into()],
            ..FilmData::default()
        };
        assert!(write_film(dir.path(), &first).unwrap());
        assert!(update_film_flags(dir.path(), "ABC-123 短", Some(true), Some(true), None).unwrap());

        let richer = FilmData {
            title: "ABC-123 更完整的标题".into(),
            magnet_links: first.magnet_links.clone(),
            category: vec!["剧情".into(), "单体".into()],
            actress: vec!["演员甲".into()],
            release_date: Some("2025-02-01".into()),
            tags: vec!["字幕".into()],
            hot_score: Some(120),
            ..FilmData::default()
        };
        let mut store = FilmStore::open(dir.path().to_path_buf());
        assert_eq!(store.len(), 1);
        assert!(store.existing_codes().contains("ABC-123"));
        assert!(store.upsert_and_flush(&richer).unwrap());
        assert!(!store.upsert_and_flush(&richer).unwrap());

        let films = read_films(dir.path()).unwrap();
        assert_eq!(films.len(), 1);
        assert_eq!(films[0].actress, vec!["演员甲".to_string()]);
        assert_eq!(films[0].hot_score, Some(120));
        // User flags must be preserved across metadata updates!
        assert!(films[0].favorite);
        assert!(films[0].watched);

        // Delete with poster cleanup
        let poster_path = dir.path().join(poster_filename(&films[0].title));
        fs::write(&poster_path, b"jpg").unwrap();
        assert_eq!(
            delete_films(dir.path(), &[films[0].title.clone()], true).unwrap(),
            1
        );
        assert!(read_films(dir.path()).unwrap().is_empty());
        assert!(!poster_path.exists());

        // Verify no leftover temp files remain in the output directory.
        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty());
    }
}
