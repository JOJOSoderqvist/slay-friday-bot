use std::sync::Arc;

use teloxide::{Bot, requests::Requester, types::ChatId};
use url::Url;

use crate::{adapter::music::common::LinksGetter, errors::ApiError};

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

    println!("song info: {:?}", song_info);

    Ok(())
}
