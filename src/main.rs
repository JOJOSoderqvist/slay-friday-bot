mod adapter;
pub mod app;
mod commands;
mod config;
mod constants;
mod content_rephraser;
mod errors;
mod generation_controller;
mod handlers;
pub mod music_searcher;
mod providers;
mod repo;
mod states;
mod utils;

use crate::app::BotApp;
use crate::config::AppConfig;
use std::process;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    let cfg = match AppConfig::new() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("error happened configuring BOT: {}", e);
            process::exit(1);
        }
    };

    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env().add_directive(cfg.log_level.into()))
        .with(fmt::layer().with_ansi(false))
        .init();

    let bot_app = BotApp::new(cfg);
    bot_app.serve().await;
}
