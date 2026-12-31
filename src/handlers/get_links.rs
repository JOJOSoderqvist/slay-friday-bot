use std::sync::Arc;

use teloxide::{Bot, payloads::EditMessageReplyMarkupSetters, requests::Requester, types::ChatId};
use url::Url;

use crate::{
    adapter::music::common::LinksGetter, errors::ApiError, handlers::utils::prepare_song_photo,
    utils::setup_inline_links_keyboard,
};

pub async fn get_song_links(
    bot: Bot,
    msg_chat_id: ChatId,
    link: String,
    links_getter: Arc<dyn LinksGetter>,
) -> Result<(), ApiError> {
    if link.trim().is_empty() {
        bot.send_message(msg_chat_id, "Укажите ссылку".to_string())
            .await?;
        return Ok(());
    }

    let parsed_link = match Url::parse(&link) {
        Ok(link) => link,
        Err(e) => {
            bot.send_message(
                msg_chat_id,
                format!("Ссылка имеет неправильный формат: {e}"),
            )
            .await?;
            return Ok(());
        }
    };

    send_song_links(&bot, msg_chat_id, parsed_link, links_getter.as_ref()).await
}

pub async fn send_song_links(
    bot: &Bot,
    chat_id: ChatId,
    link: Url,
    links_getter: &dyn LinksGetter,
) -> Result<(), ApiError> {
    let mut song_info = links_getter.fetch_song_info(link).await?;
    let keyboard = song_info
        .links
        .wait_for(|links| !links.is_empty())
        .await
        .ok()
        .and_then(|links| setup_inline_links_keyboard(&links));
    let Some(keyboard) = keyboard else {
        bot.send_message(chat_id, "Ссылок на другие стриминговые сервисы не найдено")
            .await?;
        return Ok(());
    };

    let message_id = prepare_song_photo(bot, chat_id, &song_info, keyboard)
        .await?
        .id;
    let mut links = song_info.links;
    let bot = bot.clone();
    tokio::spawn(async move {
        while links.changed().await.is_ok() {
            let keyboard = setup_inline_links_keyboard(&links.borrow_and_update());
            if let Some(keyboard) = keyboard
                && let Err(error) = bot
                    .edit_message_reply_markup(chat_id, message_id)
                    .reply_markup(keyboard)
                    .await
            {
                tracing::warn!(%error, "Failed to update song links in Telegram");
                break;
            }
        }
    });
    Ok(())
}
