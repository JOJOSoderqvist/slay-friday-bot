use crate::AppConfig;
use crate::adapter::music::common::MusicSearcher;
use crate::adapter::{
    generation::open_ai_sdk::OpenAIClient,
    moka::TrackSearchCache,
    music::{
        common::LinksGetter, links_getter::links_getter::JamShareLinksGetter,
        searcher::ITunesMusicSearcher,
    },
    postgres::PgStore,
};
use crate::commands::Command;
use crate::errors::ApiError;
use crate::generation_controller::{ContentRephraser, GenerationController, ModelPool};
use crate::handlers::{
    root_handler::{ContentGenerator, DialogueStore, MediaStore, MessageStore, handle_command},
    search_song::{TRACK_CALLBACK_PREFIX, select_track},
    slay::inline_choice_callback,
    state_dispatcher::state_dispatcher,
};
use crate::providers::Model;
use crate::repo::{
    dialogue_storage::UserDialogueStorage, media_storage_postgres::storage::PGMediaStorage,
    message_history_storage::MessageHistoryStorage,
};
use std::process;
use std::sync::Arc;
use teloxide::{dispatching::DefaultKey, prelude::*, update_listeners::webhooks};

pub struct BotApp {
    bot: Bot,
    cfg: AppConfig,
}

impl BotApp {
    pub fn new(bot_cfg: AppConfig) -> Self {
        let bot = Bot::new(bot_cfg.tg_token.clone());

        BotApp { bot, cfg: bot_cfg }
    }

    fn init_generators(&self) -> ModelPool {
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

    async fn init_deps(&self) -> DependencyMap {
        let generators = self.init_generators();

        let generation_controller =
            Arc::new(GenerationController::new(generators)) as Arc<dyn ContentGenerator>;

        let dialogue_store = Arc::new(UserDialogueStorage::new()) as Arc<dyn DialogueStore>;

        let pg_pool = match PgStore::new(self.cfg.db_conn_str.as_str()).await {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error happened configuring sticker storage: {}", e);
                process::exit(1);
            }
        };

        let media_storage = Arc::new(PGMediaStorage::new(pg_pool)) as Arc<dyn MediaStore>;

        let message_history_storage =
            Arc::new(MessageHistoryStorage::new()) as Arc<dyn MessageStore>;

        let links_getter = match JamShareLinksGetter::new(
            self.cfg.api_share_url.clone(),
            self.cfg.api_links_url.clone(),
        ) {
            Ok(getter) => Arc::new(getter) as Arc<dyn LinksGetter>,
            Err(e) => {
                eprintln!("error happened configuring links getter: {}", e);
                process::exit(1)
            }
        };

        let song_searcher = match ITunesMusicSearcher::new(self.cfg.music_searcher_url.clone()) {
            Ok(searcher) => Arc::new(searcher) as Arc<dyn MusicSearcher>,
            Err(e) => {
                eprintln!("error happened configuring music searcher: {}", e);
                process::exit(1)
            }
        };

        dptree::deps![
            generation_controller,
            media_storage,
            message_history_storage,
            dialogue_store,
            links_getter,
            song_searcher,
            TrackSearchCache::default()
        ]
    }

    async fn init_dispatcher(&self) -> Dispatcher<Bot, ApiError, DefaultKey> {
        let track_callback = dptree::filter(|query: CallbackQuery| {
            query
                .data
                .as_deref()
                .is_some_and(|data| data.starts_with(TRACK_CALLBACK_PREFIX))
        })
        .endpoint(select_track);
        let callback_handler = Update::filter_callback_query()
            .branch(track_callback)
            .endpoint(inline_choice_callback);

        let command_handler = dptree::entry()
            .filter_command::<Command>()
            .endpoint(handle_command);

        let message_handler = Update::filter_message()
            .branch(command_handler)
            .endpoint(state_dispatcher);

        let handler = dptree::entry()
            .branch(message_handler)
            .branch(callback_handler);

        let deps = self.init_deps().await;

        Dispatcher::builder(self.bot.clone(), handler)
            .enable_ctrlc_handler()
            .default_handler(|_upd| async {})
            .dependencies(deps)
            .build()
    }

    pub async fn serve(self) {
        let mut dispatcher = self.init_dispatcher().await;

        let listener = webhooks::axum(self.bot, self.cfg.webhook_options)
            .await
            .expect("Failed to start webhook listener");

        dispatcher
            .dispatch_with_listener(
                listener,
                LoggingErrorHandler::with_custom_text("Error from webhook listener"),
            )
            .await;
    }
}
