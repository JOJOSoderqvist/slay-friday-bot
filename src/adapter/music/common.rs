use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::watch;
use url::Url;

use crate::errors::ApiError;

pub const DEFAULT_SEARCHER_TIMEOUT: Duration = Duration::from_secs(5);
pub const SEARCH_RESULT_LIMIT: usize = 5;

pub const WANTED_PLATFORMS_IDS: [&str; 4] = ["apple", "spotify", "soundcloud", "yandex"];

pub type SongLinks = Vec<(String, Url)>;

#[derive(Debug)]
pub struct SongInfo {
    pub song_name: String,
    pub artists: Vec<String>,
    pub image_url: Url,
    pub links: watch::Receiver<SongLinks>,
}

pub struct TrackMatch {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub url: Url,
}

#[allow(clippy::double_must_use)]
#[async_trait]
pub trait MusicSearcher: Send + Sync {
    async fn search_by_term(&self, term: &str) -> Result<Vec<TrackMatch>, ApiError>;
}

#[allow(clippy::double_must_use)]
#[async_trait]
pub trait LinksGetter: Send + Sync {
    async fn fetch_song_info(&self, link: Url) -> Result<SongInfo, ApiError>;
}
