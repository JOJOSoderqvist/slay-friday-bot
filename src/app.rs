use crate::AppConfig;
use crate::adapter::generation::open_ai_sdk::OpenAIClient;
use crate::generation_controller::{ContentRephraser, ModelPool};
use crate::providers::Model;
use axum::Router;
use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::update_listeners::webhooks;

pub struct BotApp {
    router: Router,
    bot: Bot,
    cfg: AppConfig,
}

impl BotApp {
    pub fn new(bot_cfg: AppConfig) -> Self {
        let bot = Bot::new(bot_cfg.tg_token.clone());

        BotApp {
            router: Router::new(),
            bot,
            cfg: bot_cfg,
        }
    }

    pub fn init_rest_router(&self) -> Router {
        // TODO: do i need self??
        Router::new()
        // .route("/oauth/callback", handler![])
    }

    pub fn init_generators(&self) -> ModelPool {
        // TODO: Many clones?
        let gemini_gen = Arc::new(OpenAIClient::new(
            Model::GEMINI_MODEL,
            self.cfg.gemini_token.clone(),
        )) as Arc<dyn ContentRephraser>;

        let gemini_2_5_gen = Arc::new(OpenAIClient::new(
            Model::GEMINI_2_5_FLASH_LITE_MODEL,
            self.cfg.gemini_token.clone(),
        )) as Arc<dyn ContentRephraser>;

        let grok_gen = Arc::new(OpenAIClient::new(
            Model::GROK_MODEL,
            self.cfg.grok_token.clone(),
        )) as Arc<dyn ContentRephraser>;

        ModelPool::from(vec![gemini_gen, gemini_2_5_gen, grok_gen])
    }

    pub async fn serve(self) {
        let rest_router = self.init_rest_router();

        let wh_options_addr = self.cfg.webhook_options.address; // Use after move
        let (_listener, stop_flag, webhook_router) =
            webhooks::axum_to_router(self.bot.clone(), self.cfg.webhook_options)
                .await
                .expect("Failed to start webhook listener");

        let app = rest_router.merge(webhook_router);

        let tcp_listener = tokio::net::TcpListener::bind(wh_options_addr)
            .await
            .unwrap();

        tokio::spawn(async move {
            axum::serve(tcp_listener, app)
                .with_graceful_shutdown(stop_flag)
                .await
                .unwrap();
        });
    }
}
