use std::collections::BTreeMap;

use url::Url;

use crate::adapter::music::common::{SongLinks, WANTED_PLATFORMS_IDS};

#[derive(Debug, serde::Deserialize)]
pub struct ShareIDResponse {
    pub share_id: String,
    #[serde(rename = "song_info")]
    pub share_id_song_info: ShareIdSongInfo,
}

#[derive(Debug, serde::Deserialize)]
pub struct ShareIdSongInfo {
    #[serde(rename = "name")]
    pub song_name: String,
    pub artists: Vec<String>,
    pub image_url: Url,
}

#[derive(Debug, serde::Deserialize)]
pub struct GetLinksResponse {
    pub links: BTreeMap<String, PlatformLink>,
    #[serde(default)]
    pub loading: bool,
}

#[derive(Debug, serde::Deserialize)]
pub struct PlatformLink {
    pub platform: String,
    pub platform_id: String,
    pub url: Option<Url>,
}

impl GetLinksResponse {
    pub fn get_song_links(&self) -> SongLinks {
        self.links
            .values()
            .filter(|entry| WANTED_PLATFORMS_IDS.contains(&entry.platform_id.as_str()))
            .filter_map(|entry| {
                entry
                    .url
                    .as_ref()
                    .map(|url| (entry.platform.clone(), url.clone()))
            })
            .collect()
    }
}
