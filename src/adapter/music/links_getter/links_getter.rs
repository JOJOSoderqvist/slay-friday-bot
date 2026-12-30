use async_trait::async_trait;
use url::Url;

use crate::{
    adapter::music::{
        common::{DEFAULT_SEARCHER_TIMEOUT, LinksGetter, SongInfo},
        links_getter::dto::{GetLinksResponse, Links, ShareIDResponse},
    },
    errors::{
        ApiError::{
            self, FailedToDeserializeLinksResponse, FailedToDeserializeShareID, GetLinksURLError,
            GetShareURLError,
        },
        InitError::{self, FailedToInitLinksGetter},
    },
};

pub struct JamShareLinksGetter {
    http_client: reqwest::Client,
    api_share_url: Url,
    api_links_url: Url,
}

impl JamShareLinksGetter {
    pub fn new(api_share_url: Url, api_links_url: Url) -> Result<Self, InitError> {
        let http_client = reqwest::Client::builder()
            .timeout(DEFAULT_SEARCHER_TIMEOUT)
            .build()
            .map_err(FailedToInitLinksGetter)?;

        Ok(Self {
            http_client,
            api_share_url,
            api_links_url,
        })
    }
}

#[async_trait]
impl LinksGetter for JamShareLinksGetter {
    async fn fetch_song_links(&self, link: Url) -> Result<SongInfo, ApiError> {
        let share_id_resp = self
            .http_client
            .get(self.api_share_url.clone())
            .query(&[("url", link.as_str()), ("src", "web")])
            .send()
            .await
            .map_err(GetShareURLError)?
            .json::<ShareIDResponse>()
            .await
            .map_err(FailedToDeserializeShareID)?;

        let mut links_url = self.api_links_url.clone(); // Links url shoud NOT contain last "/"
        links_url.set_path(&share_id_resp.share_id);

        let links_response = self
            .http_client
            .get(links_url)
            .send()
            .await
            .map_err(GetLinksURLError)?
            .json::<GetLinksResponse>()
            .await
            .map_err(FailedToDeserializeLinksResponse)?;

        Ok(SongInfo {
            song_name: share_id_resp.share_id_song_info.song_name,
            artists: share_id_resp.share_id_song_info.artists,
            image_url: share_id_resp.share_id_song_info.image_url,
            links: links_response.get_song_links(),
        })
    }
}
