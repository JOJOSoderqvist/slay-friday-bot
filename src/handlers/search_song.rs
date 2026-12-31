use std::sync::Arc;

use teloxide::{
    Bot,
    dispatching::dialogue::GetChatId,
    payloads::{AnswerCallbackQuerySetters, SendMessageSetters},
    requests::Requester,
    types::{CallbackQuery, ChatId, InlineKeyboardButton, InlineKeyboardMarkup},
};
use url::Url;
use uuid::Uuid;

use crate::{
    adapter::{
        moka::TrackSearchCache,
        music::common::{LinksGetter, MusicSearcher, SEARCH_RESULT_LIMIT},
    },
    errors::ApiError,
};

use super::get_links::send_song_links;

pub const TRACK_CALLBACK_PREFIX: &str = "track:";

async fn selected_url(
    track_searches: &TrackSearchCache,
    data: Option<&str>,
    chat_id: ChatId,
) -> Option<Url> {
    let (search_id, index) = data?.strip_prefix(TRACK_CALLBACK_PREFIX)?.split_once(':')?;
    let key = (chat_id, search_id.parse::<Uuid>().ok()?);
    let index = index.parse::<usize>().ok()?;
    track_searches.get(key, index).await
}

pub async fn search_song(
    bot: Bot,
    msg_chat_id: ChatId,
    query: String,
    songs_searcher: Arc<dyn MusicSearcher>,
    track_searches: TrackSearchCache,
) -> Result<(), ApiError> {
    let query = query.trim();
    if query.is_empty() {
        bot.send_message(msg_chat_id, "Запрос пустой").await?;
        return Ok(());
    }

    let mut tracks = songs_searcher.search_by_term(query).await?;
    tracks.truncate(SEARCH_RESULT_LIMIT);
    if tracks.is_empty() {
        bot.send_message(msg_chat_id, "Треков по запросу не найдено")
            .await?;
        return Ok(());
    }

    let search_id = Uuid::new_v4();
    let keyboard = InlineKeyboardMarkup::new(tracks.iter().enumerate().map(|(index, track)| {
        let mut label = format!("{} — {}", track.title, track.artist);
        let has_same_title_and_artist = tracks.iter().enumerate().any(|(other_index, other)| {
            other_index != index && other.title == track.title && other.artist == track.artist
        });
        if has_same_title_and_artist && let Some(album) = &track.album {
            label.push_str(&format!(" ({album})"));
        }
        vec![InlineKeyboardButton::callback(
            label,
            format!("{TRACK_CALLBACK_PREFIX}{search_id}:{index}"),
        )]
    }));

    let key = (msg_chat_id, search_id);
    let urls = tracks.into_iter().map(|track| track.url).collect();
    track_searches.insert(key, urls).await;

    if let Err(error) = bot
        .send_message(msg_chat_id, "Выберите трек")
        .reply_markup(keyboard)
        .await
    {
        track_searches.invalidate(key).await;
        return Err(error.into());
    }

    Ok(())
}

pub async fn select_track(
    bot: Bot,
    query: CallbackQuery,
    track_searches: TrackSearchCache,
    links_getter: Arc<dyn LinksGetter>,
) -> Result<(), ApiError> {
    let Some(chat_id) = query.chat_id() else {
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };
    let Some(link) = selected_url(&track_searches, query.data.as_deref(), chat_id).await else {
        bot.answer_callback_query(query.id)
            .text("Результаты поиска устарели. Повторите /search.")
            .await?;
        return Ok(());
    };

    bot.answer_callback_query(query.id).await?;
    if let Err(error) = send_song_links(&bot, chat_id, link, links_getter.as_ref()).await {
        tracing::warn!(%error, "Failed to send links for selected track");
        bot.send_message(chat_id, "Не удалось отправить ссылки. Попробуйте ещё раз.")
            .await?;
    }
    Ok(())
}
