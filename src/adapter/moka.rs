use std::{sync::Arc, time::Duration};

use moka::future::Cache;
use teloxide::types::ChatId;
use url::Url;
use uuid::Uuid;

const TRACK_SEARCH_TTL: Duration = Duration::from_mins(5);
const TRACK_SEARCH_MAX_ENTRIES: u64 = 1024;

#[derive(Clone)]
pub struct TrackSearchCache {
    entries: Cache<(ChatId, Uuid), Arc<[Url]>>, // TODO: Надо потом переделать это в переиспользуемый кеш
}

impl Default for TrackSearchCache {
    fn default() -> Self {
        Self {
            entries: Cache::builder()
                .max_capacity(TRACK_SEARCH_MAX_ENTRIES)
                .time_to_live(TRACK_SEARCH_TTL)
                .build(),
        }
    }
}

impl TrackSearchCache {
    pub async fn insert(&self, key: (ChatId, Uuid), urls: Vec<Url>) {
        self.entries.insert(key, urls.into()).await;
    }

    pub async fn get(&self, key: (ChatId, Uuid), index: usize) -> Option<Url> {
        self.entries.get(&key).await?.get(index).cloned()
    }

    pub async fn invalidate(&self, key: (ChatId, Uuid)) {
        self.entries.invalidate(&key).await;
    }
}
