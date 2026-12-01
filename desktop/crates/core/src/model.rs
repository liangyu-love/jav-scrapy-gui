use serde::{Deserialize, Deserializer, Serialize};

pub const DEFAULT_BASE_URL: &str = "https://www.javbus.com";
pub const FILM_DATA_FILE: &str = "filmData.json";
pub const ANTIBLOCK_FILE: &str = ".jav-scrapy-antiblock-urls.json";

fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MagnetLink {
    #[serde(default, deserialize_with = "null_as_default")]
    pub link: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub size: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Metadata {
    pub title: String,
    pub gid: String,
    pub img: String,
    pub uc: String,
    pub category: Vec<String>,
    pub actress: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum CrawlSort {
    #[default]
    Latest,
    Hot,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FilmData {
    #[serde(default, deserialize_with = "null_as_default")]
    pub title: String,
    #[serde(
        default,
        rename = "magnetLinks",
        deserialize_with = "null_as_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub magnet_links: Vec<MagnetLink>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub category: Vec<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub actress: Vec<String>,
    #[serde(
        default,
        rename = "releaseDate",
        skip_serializing_if = "Option::is_none"
    )]
    pub release_date: Option<String>,
    #[serde(
        default,
        deserialize_with = "null_as_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub tags: Vec<String>,
    #[serde(
        default,
        rename = "hotScore",
        skip_serializing_if = "Option::is_none"
    )]
    pub hot_score: Option<u32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub favorite: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub watched: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub downloaded: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageLimits {
    pub index: usize,
    pub detail: usize,
    pub files: usize,
    pub images: usize,
}

pub fn stage_limits(parallel: usize) -> StageLimits {
    let parallel = parallel.max(1);
    StageLimits {
        index: parallel,
        detail: ((parallel as f64) * 0.75).floor().max(1.0) as usize,
        files: (parallel * 2).max(2),
        images: ((parallel as f64) * 0.5).floor().max(1.0) as usize,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CrawlProgress {
    pub saved: u64,
    pub target: u64,
    pub skipped: u64,
    pub failed: u64,
    pub in_flight: usize,
    pub page: u32,
    pub elapsed_secs: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta_secs: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_title: Option<String>,
    pub phase: String,
}

#[derive(Debug, Clone)]
pub enum EngineEvent {
    Log {
        level: LogLevel,
        message: String,
    },
    Progress(CrawlProgress),
    FilmSaved {
        title: String,
        code: Option<String>,
        saved: u64,
    },
    Finished {
        saved: u64,
    },
    Cancelled,
    Failed {
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_four_matches_pipeline_ratios() {
        let limits = stage_limits(4);
        assert_eq!(limits.index, 4);
        assert_eq!(limits.detail, 3);
        assert_eq!(limits.files, 8);
        assert_eq!(limits.images, 2);
    }

    #[test]
    fn small_parallel_keeps_at_least_one_worker() {
        let limits = stage_limits(1);
        assert_eq!(limits.detail, 1);
        assert_eq!(limits.images, 1);
        assert_eq!(limits.files, 2);
    }
}
