use async_trait::async_trait;
use url::Url;

use crate::{
    adapter::music::common::{
        DEFAULT_SEARCHER_TIMEOUT, MusicSearcher, SEARCH_RESULT_LIMIT, TrackMatch,
    },
    errors::{
        ApiError::{self, FailedToDeserializeSearcherResponse, GetTermError},
        InitError::{self, FailedToInitSearcher},
    },
};

use super::dto::SearchTermResponse;

pub struct ITunesMusicSearcher {
    http_client: reqwest::Client,
    searcher_url: Url,
}

impl ITunesMusicSearcher {
    pub fn new(searcher_url: Url) -> Result<Self, InitError> {
        let http_client = reqwest::Client::builder()
            .timeout(DEFAULT_SEARCHER_TIMEOUT)
            .build()
            .map_err(FailedToInitSearcher)?;

        Ok(Self {
            http_client,
            searcher_url,
        })
    }
}

#[async_trait]
impl MusicSearcher for ITunesMusicSearcher {
    async fn search_by_term(&self, term: &str) -> Result<Vec<TrackMatch>, ApiError> {
        let response = self
            .http_client
            .get(self.searcher_url.clone())
            .query(&[("term", term), ("media", "music"), ("entity", "song")])
            .query(&[("limit", SEARCH_RESULT_LIMIT)])
            .send()
            .await
            .map_err(GetTermError)?
            .error_for_status()
            .map_err(GetTermError)?
            .json::<SearchTermResponse>()
            .await
            .map_err(FailedToDeserializeSearcherResponse)?;

        Ok(response
            .results
            .into_iter()
            .map(|track| TrackMatch {
                title: track.track_name,
                artist: track.artist_name,
                album: track.collection_name,
                url: track.track_view_url,
            })
            .collect())
    }
}
