use async_trait::async_trait;
use reqwest::{Client, header::RETRY_AFTER};
use std::time::Duration;
use tokio::{
    sync::watch,
    time::{sleep, timeout},
};
use url::Url;

use crate::{
    adapter::music::{
        common::{
            DEFAULT_SEARCHER_TIMEOUT, LinksGetter, SongInfo, SongLinks, WANTED_PLATFORMS_IDS,
        },
        links_getter::dto::{GetLinksResponse, ShareIDResponse},
    },
    errors::{
        ApiError::{
            self, FailedToDeserializeLinksResponse, FailedToDeserializeShareID, GetLinksURLError,
            GetShareURLError,
        },
        InitError::{self, FailedToInitLinksGetter},
    },
};

const LINKS_POLL_INTERVAL: Duration = Duration::from_secs(2);
const LINKS_POLL_TIMEOUT: Duration = Duration::from_secs(12);

pub struct JamShareLinksGetter {
    http_client: Client,
    api_share_url: Url,
    api_links_url: Url,
}

impl JamShareLinksGetter {
    pub fn new(api_share_url: Url, api_links_url: Url) -> Result<Self, InitError> {
        let http_client = Client::builder()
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
    async fn fetch_song_info(&self, link: Url) -> Result<SongInfo, ApiError> {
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

        let links_url = self.api_links_url.join(&share_id_resp.share_id)?;
        let links_response = self
            .http_client
            .get(links_url.clone())
            .send()
            .await
            .map_err(GetLinksURLError)?
            .error_for_status()
            .map_err(GetLinksURLError)?
            .json::<GetLinksResponse>()
            .await
            .map_err(FailedToDeserializeLinksResponse)?;
        let initial_links = links_response.get_song_links();
        let should_refresh = initial_links.len() < WANTED_PLATFORMS_IDS.len()
            && (links_response.loading || initial_links.len() <= 1);
        let (updates, links) = watch::channel(initial_links);
        if should_refresh {
            tokio::spawn(refresh_links(
                self.http_client.clone(),
                links_url,
                links_response,
                updates,
            ));
        }

        Ok(SongInfo {
            song_name: share_id_resp.share_id_song_info.song_name,
            artists: share_id_resp.share_id_song_info.artists,
            image_url: share_id_resp.share_id_song_info.image_url,
            links,
        })
    }
}

async fn refresh_links(
    client: Client,
    links_url: Url,
    mut link_bundle: GetLinksResponse,
    updates: watch::Sender<SongLinks>,
) {
    let refresh = async {
        let mut delay = LINKS_POLL_INTERVAL;
        loop {
            sleep(delay).await;
            delay = LINKS_POLL_INTERVAL;
            let response = match client.get(links_url.clone()).send().await {
                Ok(response) => response,
                Err(error) => {
                    tracing::warn!(%error, "Failed to refresh song links");
                    continue;
                }
            };

            let status = response.status();
            if status.is_server_error() {
                tracing::warn!(%status, "Failed to refresh song links");
                if let Some(retry_after) = response.headers().get(RETRY_AFTER) {
                    let Ok(seconds) = retry_after.to_str().unwrap_or_default().parse::<u64>()
                    else {
                        return;
                    };
                    delay = delay.max(Duration::from_secs(seconds).min(LINKS_POLL_TIMEOUT));
                }
                continue;
            }

            if !status.is_success() {
                tracing::warn!(%status, "Failed to refresh song links");
                return;
            }
            let response = match response.json::<GetLinksResponse>().await {
                Ok(response) => response,
                Err(error) => {
                    tracing::warn!(%error, "Failed to decode refreshed song links");
                    return;
                }
            };
            link_bundle.links.extend(
                response
                    .links
                    .into_iter()
                    .filter(|(_, entry)| entry.url.is_some()),
            );
            let links = link_bundle.get_song_links();
            let complete = links.len() >= WANTED_PLATFORMS_IDS.len();
            updates.send_if_modified(|previous| {
                if *previous == links {
                    return false;
                }
                *previous = links;
                true
            });
            if complete {
                return;
            }
        }
    };
    tokio::select! {
        _ = updates.closed() => {},
        _ = timeout(LINKS_POLL_TIMEOUT, refresh) => {},
    }
}
