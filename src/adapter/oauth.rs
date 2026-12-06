use oauth2::basic::BasicClient;
use oauth2::{ClientId, ClientSecret, RedirectUrl};
use crate::errors::AppConfigError;
use crate::errors::AppConfigError::FailedToParseRedirectURL;


pub struct OauthClient {
    oauth: BasicClient,
    http_client: reqwest::Client
}

impl OauthClient {
    pub fn new(client_id: String, client_secret: String, redirect_url: String) -> Result<Self, AppConfigError> {
        let http_client = reqwest::ClientBuilder::new()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("Client should build");

        let oauth = BasicClient::new(ClientId::new(client_id))
            .set_client_secret(ClientSecret::new(client_secret))
            .set_redirect_uri(RedirectUrl::new(redirect_url).map_err(FailedToParseRedirectURL)?);

        Ok(OauthClient{
            oauth,
            http_client,
        })
    }

    pub async fn get_auth_token(&self) ->  {

    }
}