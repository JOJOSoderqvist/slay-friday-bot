use url::Url;

#[derive(Debug, serde::Deserialize)]
pub struct SearchTermResponse {
    pub results: Vec<ITunesTrack>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ITunesTrack {
    pub track_name: String,
    pub artist_name: String,
    pub collection_name: Option<String>,
    pub track_view_url: Url,
}
