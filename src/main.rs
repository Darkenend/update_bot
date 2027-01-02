//! Runs the update bot, checks enabled RSS feeds, and posts new updates.
//!
//! Feed selection is controlled by `ENABLED_GAMES`; when unset, all registered
//! feeds are checked. `UPDATE_CHANNEL_ID` controls where updates are posted.

use chrono::{DateTime, FixedOffset, Local, Timelike};
use fluxer_builders::{EmbedBuilder, MessagePayload};
use fluxer_core::client::typed_events::DispatchEvent;
use fluxer_core::client::{Client, ClientOptions};
use fluxer_rest::Rest;
use std::collections::HashSet;
use std::error::Error;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

mod game_config;
mod game_feed;
mod games;
mod rss_reader;

/// Starts the bot client, update monitor, and message-command handler.
#[tokio::main]
async fn main() {
    let dotenv_result = dotenvy::dotenv();
    let env_filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) if std::env::var_os("RUST_LOG").is_none() => EnvFilter::new("info"),
        Err(error) => {
            eprintln!("Invalid RUST_LOG environment variable: {error}");
            std::process::exit(1);
        }
    };
    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    if let Err(error) = dotenv_result {
        tracing::warn!("Could not load .env file: {error}");
    }

    let enabled_games_setting = match std::env::var("ENABLED_GAMES") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(std::env::VarError::NotUnicode(_)) => {
            tracing::error!("ENABLED_GAMES must contain valid text");
            std::process::exit(1);
        }
    };
    let enabled_games = match game_config::parse_enabled_games(enabled_games_setting.clone()) {
        Ok(games) => Arc::new(games),
        Err(error) => {
            tracing::error!("{error}");
            std::process::exit(1);
        }
    };
    let enabled_game_names = game_config::GAME_CATALOG
        .iter()
        .filter(|game| enabled_games.contains(game.key))
        .map(|game| game.display_name)
        .collect::<Vec<_>>();
    tracing::info!(games = %enabled_game_names.join(", "), "Configured game feeds");
    tracing::debug!(
        enabled_games = ?enabled_games_setting,
        "ENABLED_GAMES environment variable"
    );

    let token = std::env::var("BOT_TOKEN").unwrap_or_else(|_| {
        tracing::error!("BOT_TOKEN environment variable is not set");
        std::process::exit(1);
    });
    let bot_user_id = token
        .split_once('.')
        .map(|(user_id, _)| user_id)
        .filter(|user_id| !user_id.is_empty())
        .unwrap_or_else(|| {
            tracing::error!("BOT_TOKEN must start with the bot user ID followed by '.'");
            std::process::exit(1);
        })
        .to_owned();

    let update_channel_id = std::env::var("UPDATE_CHANNEL_ID")
        .ok()
        .filter(|channel_id| !channel_id.trim().is_empty());

    let options = ClientOptions {
        intents: 0,
        wait_for_guilds: true,
        ..Default::default()
    };

    let mut client = Client::new(options);
    client.rest.set_token(token.clone()).await;
    let monitor_rest = client.rest.clone();
    let update_check_lock = Arc::new(Mutex::new(()));
    let _game_monitor = tokio::spawn(monitor_game_updates(
        monitor_rest,
        update_channel_id.clone(),
        bot_user_id.clone(),
        update_check_lock.clone(),
        enabled_games.clone(),
    ));
    let rest: Rest = client.rest.clone();

    client.on_typed(move |event| {
        let rest = rest.clone();
        let update_channel_id = update_channel_id.clone();
        let bot_user_id = bot_user_id.clone();
        let update_check_lock = update_check_lock.clone();
        let enabled_games = enabled_games.clone();
        Box::pin(async move {
            match event {
                DispatchEvent::Ready => {
                    tracing::info!("Bot is ready");
                }

                DispatchEvent::MessageCreate { message, .. } => {
                    if message.content.trim() == "!ping" {
                        let embed = EmbedBuilder::new().title("Pong!").color(0x5865F2).build();

                        let payload = MessagePayload::new().add_embed(embed).build();

                        if let Err(e) = message.send(&rest, &payload).await {
                            tracing::error!("send: {e}");
                        }
                    } else if message.content.trim() == "!updates" {
                        let command_channel_id = message.channel_id.to_string();
                        if update_channel_id
                            .as_deref()
                            .is_some_and(|channel_id| channel_id != command_channel_id)
                        {
                            let payload = MessagePayload::new()
                                .content("Run `!updates` in the configured update channel.")
                                .build();
                            if let Err(error) = message.send(&rest, &payload).await {
                                tracing::error!("send update-command response: {error}");
                            }
                            return;
                        }

                        let result = {
                            let _guard = update_check_lock.lock().await;
                            check_all_game_updates(
                                &rest,
                                update_channel_id.as_deref(),
                                &bot_user_id,
                                &enabled_games,
                            )
                            .await
                        };
                        let response = result
                            .into_iter()
                            .map(|(game, result)| match result {
                                Ok(UpdateCheckOutcome::Posted(title)) => {
                                    format!("{game}: posted {title}")
                                }
                                Ok(UpdateCheckOutcome::UpToDate(title)) => {
                                    format!("{game}: already up to date ({title})")
                                }
                                Ok(UpdateCheckOutcome::LoggedOnly(title)) => format!(
                                    "{game}: latest is {title}; set UPDATE_CHANNEL_ID to post it"
                                ),
                                Ok(UpdateCheckOutcome::NoUpdates) => {
                                    format!("{game}: no matching updates found")
                                }
                                Err(error) => {
                                    tracing::error!(game, "Manual update check failed: {error}");
                                    format!("{game}: check failed; see the bot logs")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        let payload = MessagePayload::new().content(response).build();
                        if let Err(error) = message.send(&rest, &payload).await {
                            tracing::error!("send update-command response: {error}");
                        }
                    }
                }

                _ => {}
            }
        })
    });

    if let Err(e) = client.login(&token).await {
        tracing::error!("login: {e:?}");
    }
}

/// Periodically checks enabled feeds and logs any failures.
async fn monitor_game_updates(
    rest: Rest,
    update_channel_id: Option<String>,
    bot_user_id: String,
    update_check_lock: Arc<Mutex<()>>,
    enabled_games: Arc<HashSet<&'static str>>,
) {
    if update_channel_id.is_none() {
        tracing::warn!("UPDATE_CHANNEL_ID is not set; game updates will only be logged");
    }

    loop {
        {
            let _guard = update_check_lock.lock().await;
            for (game, result) in check_all_game_updates(
                &rest,
                update_channel_id.as_deref(),
                &bot_user_id,
                &enabled_games,
            )
            .await
            {
                if let Err(error) = result {
                    tracing::error!(game, "Failed to check for updates: {error}");
                }
            }
        }

        tokio::time::sleep(duration_until_next_hour()).await;
    }
}

/// Describes the result of checking a single game's feed.
enum UpdateCheckOutcome {
    /// A new update was posted to the configured channel.
    Posted(String),
    /// The channel already contains this update or a newer one.
    UpToDate(String),
    /// The latest update was logged because no update channel is configured.
    LoggedOnly(String),
    /// The feed had no valid, matching updates.
    NoUpdates,
}

/// Result returned by one feed check.
type GameCheckResult = Result<UpdateCheckOutcome, Box<dyn Error + Send + Sync>>;

/// Checks only the feeds whose keys are present in the enabled-game set.
macro_rules! check_game_feeds {
    ($rest:expr, $update_channel_id:expr, $bot_user_id:expr, $enabled_games:expr; $($feed:ty => $key:literal),+ $(,)?) => {{
        let mut results = Vec::new();
        $(
            if $enabled_games.contains($key) {
                results.push((
                    <$feed as game_feed::GameFeed>::DISPLAY_NAME,
                    check_game_updates::<$feed>($rest, $update_channel_id, $bot_user_id).await,
                ));
            }
        )+
        results
    }};
}

/// Checks all enabled game feeds and labels each result with its display name.
async fn check_all_game_updates(
    rest: &Rest,
    update_channel_id: Option<&str>,
    bot_user_id: &str,
    enabled_games: &HashSet<&'static str>,
) -> Vec<(&'static str, GameCheckResult)> {
    check_game_feeds!(
        rest,
        update_channel_id,
        bot_user_id,
        enabled_games;
        games::marathon::MarathonFeed => "marathon",
        games::deadlock::DeadlockFeed => "deadlock",
        games::teamfortress2::TeamFortress2Feed => "teamfortress2",
        games::gfl2_haoplay::GFL2HaoplayFeed => "gfl2_haoplay",
        games::poe2::POE2Feed => "poe2",
    )
}

/// Fetches a feed, selects its newest dated item, and posts it when appropriate.
async fn check_game_updates<F: game_feed::GameFeed>(
    rest: &Rest,
    update_channel_id: Option<&str>,
    bot_user_id: &str,
) -> GameCheckResult {
    let items = rss_reader::fetch_feed::<F>().await?;
    let mut dated_items = Vec::with_capacity(items.len());
    for item in items {
        match rss_reader::parse_feed_item_date(&item.item) {
            Ok(published_at) => dated_items.push((published_at, item)),
            Err(error) => {
                tracing::error!(
                    game = F::DISPLAY_NAME,
                    "Could not parse update date: {error}"
                );
            }
        }
    }

    let Some((latest_date, latest_item)) = dated_items
        .iter()
        .max_by(|(left, _), (right, _)| rss_reader::compare_dates(left, right))
    else {
        return Ok(UpdateCheckOutcome::NoUpdates);
    };

    let title = latest_item.item.title().unwrap_or_default().to_owned();
    if let Some(channel_id) = update_channel_id {
        let last_posted_date =
            latest_posted_update_date::<F>(rest, channel_id, bot_user_id, &dated_items).await?;
        if !rss_reader::is_newer_than(latest_date, last_posted_date.as_ref()) {
            tracing::debug!(game = F::DISPLAY_NAME, "No newer updates to post");
            return Ok(UpdateCheckOutcome::UpToDate(title));
        }

        let publication_timestamp = rss_reader::format_embed_timestamp(latest_date);
        let payload = F::build_update_payload(latest_item, &publication_timestamp);
        let route = fluxer_types::Routes::channel_messages(channel_id);
        rest.post::<fluxer_types::message::ApiMessage>(&route, Some(&payload))
            .await?;
        tracing::info!(game = F::DISPLAY_NAME, title, "Posted new update");
        Ok(UpdateCheckOutcome::Posted(title))
    } else {
        tracing::info!(
            game = F::DISPLAY_NAME,
            title,
            published = latest_item.item.pub_date().unwrap_or_default(),
            "Latest update (not sent)"
        );
        Ok(UpdateCheckOutcome::LoggedOnly(title))
    }
}

/// Finds the publication date of the newest update posted by this bot.
///
/// Channel history is paginated until a message matching this feed is found or
/// the available history is exhausted.
async fn latest_posted_update_date<F: game_feed::GameFeed>(
    rest: &Rest,
    channel_id: &str,
    bot_user_id: &str,
    feed_items: &[(DateTime<FixedOffset>, rss_reader::FeedItem)],
) -> Result<Option<DateTime<FixedOffset>>, Box<dyn Error + Send + Sync>> {
    let base_route = fluxer_types::Routes::channel_messages(channel_id);
    let mut before = None;

    loop {
        let route = match before.as_deref() {
            Some(message_id) => format!("{base_route}?limit=100&before={message_id}"),
            None => format!("{base_route}?limit=100"),
        };
        let messages: Vec<fluxer_types::message::ApiMessage> = rest.get(&route).await?;
        if messages.is_empty() {
            return Ok(None);
        }

        let oldest_message_id = messages
            .last()
            .map(|message| message.id.to_string())
            .expect("nonempty page has a last message");

        let mut latest_in_page = None;
        for message in &messages {
            if message.author.id.to_string() != bot_user_id {
                continue;
            }

            let Some(published_at) = message_update_date::<F>(message, feed_items)? else {
                continue;
            };
            let sent_at = rss_reader::parse_date(&message.timestamp)?;
            if latest_in_page.as_ref().is_none_or(|(latest_sent_at, _)| {
                rss_reader::is_newer_than(&sent_at, Some(latest_sent_at))
            }) {
                latest_in_page = Some((sent_at, published_at));
            }
        }

        if let Some((_, published_at)) = latest_in_page {
            return Ok(Some(published_at));
        }
        if messages.len() < 100 {
            return Ok(None);
        }
        if before.as_deref() == Some(oldest_message_id.as_str()) {
            return Err(std::io::Error::other("channel history pagination did not advance").into());
        }
        before = Some(oldest_message_id);
    }
}

/// Extracts the publication date for the latest matching embed in a message.
///
/// If the embed has no native timestamp, the feed item date is used when
/// available; otherwise the message timestamp is used.
fn message_update_date<F: game_feed::GameFeed>(
    message: &fluxer_types::message::ApiMessage,
    feed_items: &[(DateTime<FixedOffset>, rss_reader::FeedItem)],
) -> Result<Option<DateTime<FixedOffset>>, Box<dyn Error + Send + Sync>> {
    let mut latest = None;

    for embed in message.embeds.as_deref().unwrap_or_default() {
        if !F::matches_update_embed(embed) {
            continue;
        }

        let published_at =
            if let Some(published_at) = rss_reader::parse_embed_publication_date(embed)? {
                published_at
            } else if let Some((date, _)) = feed_items
                .iter()
                .find(|(_, item)| F::article_url(item).as_deref() == embed.url.as_deref())
            {
                date.clone()
            } else {
                tracing::warn!(
                    url = embed.url.as_deref().unwrap_or_default(),
                    "Using message timestamp for a previous post without a publication date"
                );
                rss_reader::parse_date(&message.timestamp)?
            };

        if latest
            .as_ref()
            .is_none_or(|latest_date: &DateTime<FixedOffset>| {
                rss_reader::is_newer_than(&published_at, Some(latest_date))
            })
        {
            latest = Some(published_at);
        }
    }

    Ok(latest)
}

/// Returns the duration remaining until the next local clock hour.
fn duration_until_next_hour() -> Duration {
    let now = Local::now();
    let seconds_into_hour = u64::from(now.minute()) * 60 + u64::from(now.second());

    Duration::from_secs(60 * 60 - seconds_into_hour)
        - Duration::from_nanos(u64::from(now.nanosecond()))
}
