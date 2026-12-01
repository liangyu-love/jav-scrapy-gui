//! JAV 爬虫核心：请求、解析、四段流水线和结果文件。

pub mod antiblock;
pub mod cloudflare;
pub mod config;
pub mod error;
pub mod files;
pub mod http;
pub mod magnets;
pub mod model;
pub mod parser;
pub mod pipeline;
pub mod proxy;
pub mod results;

pub use cloudflare::{browser_missing_message, find_browser};
pub use config::{parse_code_list, parse_crawl_args, CrawlArgs, CrawlOptions};
pub use error::{Error, Result};
pub use model::{
    stage_limits, CrawlProgress, CrawlSort, EngineEvent, FilmData, LogLevel, MagnetLink, Metadata,
    StageLimits,
};
pub use pipeline::{crawl, prepare_crawl, prepare_update, update_antiblock, CrawlSummary};
pub use results::{load_gallery, Gallery, GalleryItem};
