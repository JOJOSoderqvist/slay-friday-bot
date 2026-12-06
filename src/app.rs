use crate::AppConfig;
use crate::adapter::generation::open_ai_sdk::OpenAIClient;
use crate::generation_controller::{ContentRephraser, ModelPool};
use crate::providers::Model;
use axum::Router;
use std::sync::Arc;
use teloxide::handler;
use teloxide::prelude::*;
use teloxide::update_listeners::webhooks;
use teloxide::update_listeners::webhooks::{axum_no_setup, Options};

pub struct BotApp {
    router: Router,
    bot: Bot,
    cfg: AppConfig,
    webhook_options: Options
}

impl BotApp {
    pub fn new(bot_cfg: AppConfig) -> Self {
        let bot = Bot::new(bot_cfg.tg_token.clone());
        let webhook_options = Options::new(bot_cfg.socket_addr, bot_cfg.webhook_url.clone()); // TODO: clone xddd

        BotApp {
            router: Router::new(),
            bot,
            cfg: bot_cfg,
            webhook_options,
        }
    }

    pub fn init_rest_router(&self) -> Router { // TODO: do i need self??
        Router::new()
            .route("/oauth/callback", handler![])
    }

    pub fn init_generators(&self) -> ModelPool {

        let gemini_gen = Arc::new(OpenAIClient::new(
            Model::GEMINI_MODEL,
            self.cfg.gemini_token.clone(),
        )) as Arc<dyn ContentRephraser>;

        let gemini_2_5_gen = Arc::new(OpenAIClient::new(
            Model::GEMINI_2_5_FLASH_LITE_MODEL,
            self.cfg.gemini_token,
        )) as Arc<dyn ContentRephraser>;

        let grok_gen = Arc::new(OpenAIClient::new(
            Model::GROK_MODEL,
            self.cfg.grok_token,
        )) as Arc<dyn ContentRephraser>;

        ModelPool::from(Vec::from([gemini_gen, gemini_2_5_gen, grok_gen])) // TODO:  Why is vec![] aint working tho?
    }

    pub async fn serve(&self) {
        let (mut listener, stop_flag, webhook_router) =
            webhooks::axum_to_router(self.bot.clone(), self.webhook_options)
            .await
            .expect("Failed to start webhook listener");

        let app = BotApp::init_rest_router(self)
            .merge(webhook_router);

        let tcp_listener = tokio::net::TcpListener::bind(self.cfg.).await.unwrap();

        tokio::spawn(async move {
            axum::serve(tcp_listener, app)
                .with_graceful_shutdown(stop_flag)
                .await
                .unwrap();
        });

    }
}