use async_trait::async_trait;
use url::Url;

use crate::{
    adapter::music::{
        common::{DEFAULT_SEARCHER_TIMEOUT, MusicSearcher},
        searcher::dto::SearchTermResponse,
    },
    errors::{
        ApiError::{self, FailedToDeserializeSearcherResponse, GetTermError},
        InitError::{self, FailedToInitSearcher},
    },
};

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
    async fn search_by_term(&self, term: &str) -> Result<SearchTermResponse, ApiError> {
        self.http_client
            .get(self.searcher_url.clone())
            .query(&[
                ("term", term),
                ("media", "music"),
                ("entity", "song"),
                ("limit", "5"),
            ])
            .send()
            .await
            .map_err(GetTermError)?
            .json::<SearchTermResponse>()
            .await
            .map_err(FailedToDeserializeSearcherResponse)
    }
}
