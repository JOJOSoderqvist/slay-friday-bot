use url::Url;

#[derive(Debug, serde::Deserialize)]
pub struct SearchTermResponse {
    pub results: Vec<SearchTermResponseResults>,
}

#[derive(Debug, serde::Deserialize)]
pub struct SearchTermResponseResults {
    #[serde(rename = "wrapperType")]
    pub wrapper_type: String,
    pub kind: String,
    #[serde(rename = "trackViewUrl")]
    pub track_view_url: Url,
}
