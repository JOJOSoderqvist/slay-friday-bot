use std::sync::Arc;

use teloxide::{
    Bot,
    payloads::SendPhotoSetters,
    requests::Requester,
    types::{ChatId, InputFile},
};
use url::Url;

use crate::{
    adapter::music::common::LinksGetter, errors::ApiError, utils::setup_inline_links_keyboard,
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

    let song_info = links_getter.fetch_song_info(parsed_link).await?;
    let links_keyboard = match setup_inline_links_keyboard(&song_info.links) {
        Some(keyboard) => keyboard,
        None => {
            bot.send_message(
                msg_chat_id,
                "Ссылок на другие стриминговые сервисы не найдено",
            )
            .await?;
            return Ok(());
        }
    };

    bot.send_photo(msg_chat_id, InputFile::url(song_info.image_url))
        .caption(format!(
            "{} - {}",
            song_info.artists.join(","),
            song_info.song_name
        ))
        .reply_markup(links_keyboard)
        .await?;

    Ok(())
}
