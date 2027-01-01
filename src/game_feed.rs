//! Shared embed construction and formatting behavior for game-specific feeds.
//!
//! Implementations provide feed metadata and matching rules while reusing the
//! common RSS description, image fallback, URL-resolution, and payload logic.

use crate::rss_reader::{self, FeedItem, FeedSpec};
use fluxer_builders::{EmbedBuilder, MessagePayload, MessagePayloadData};
use fluxer_types::embed::ApiEmbed;
use regex::Regex;
use std::sync::LazyLock;

static MARKDOWN_LINKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[([^\]]+)\]\((https?://[^)\s]+)\)").expect("the Markdown link regex is valid")
});

/// Replaces Markdown links with their destination and unwraps Steam link-filter URLs.
///
/// For example, `[patch notes](https://steamcommunity.com/linkfilter/?u=https%3A%2F%2Fexample.com%2Fpatch)`
/// becomes `https://example.com/patch`.
pub(crate) fn remove_steam_linkfilter(markdown: &str) -> String {
    MARKDOWN_LINKS
        .replace_all(markdown, |captures: &regex::Captures<'_>| {
            unmask_steam_link(&captures[2])
        })
        .into_owned()
}

/// Decodes a Steam link-filter URL to its original destination when possible.
fn unmask_steam_link(link: &str) -> String {
    let Ok(url) = reqwest::Url::parse(link) else {
        return link.to_owned();
    };
    if url.host_str() != Some("steamcommunity.com")
        || url.path().trim_end_matches('/') != "/linkfilter"
    {
        return link.to_owned();
    }

    url.query_pairs()
        .find(|(key, _)| key == "u")
        .map(|(_, value)| value.into_owned())
        .unwrap_or_else(|| link.to_owned())
}

/// Shared embed behavior for game-specific RSS feeds.
///
/// Implementations provide their game metadata and feed matching rules, and can
/// override the formatting hooks when their feed needs special handling.
pub(crate) trait GameFeed: FeedSpec {
    /// Name displayed as the embed author.
    const DISPLAY_NAME: &'static str;

    /// Optional icon displayed beside the author name.
    const ICON_URL: Option<&'static str>;

    /// Embed accent color as an RGB integer, such as `0x3F5D4D`.
    const EMBED_COLOR: u32;

    /// Optional image used when the RSS item has no image.
    const DEFAULT_IMAGE_URL: Option<&'static str>;

    /// Returns whether an embed in channel history belongs to this feed.
    fn matches_update_embed(embed: &ApiEmbed) -> bool;

    /// Converts an RSS description to Markdown and applies the shared length limit.
    ///
    /// Returns `None` when the cleaned description is empty.
    fn format_description(description: &str) -> Option<String> {
        let markdown = rss_reader::clean_html_to_markdown(description);
        if markdown.is_empty() {
            return None;
        }
        let description = Self::decorate_description(&markdown);
        Some(rss_reader::limit_description_length(&description))
    }

    /// Applies feed-specific styling to an already-cleaned Markdown description.
    fn decorate_description(description: &str) -> String {
        description.to_owned()
    }

    /// Selects the item image, falling back to [`Self::DEFAULT_IMAGE_URL`].
    fn image_url(item: &FeedItem) -> Option<String> {
        Self::preferred_image_url(item)
            .or_else(|| item.image_url.clone())
            .or_else(|| Self::DEFAULT_IMAGE_URL.map(str::to_owned))
    }

    /// Returns a feed-specific image that takes precedence over RSS and default images.
    fn preferred_image_url(_item: &FeedItem) -> Option<String> {
        None
    }

    /// Builds the standard update payload, applying this feed's formatting hooks.
    ///
    /// `publication_timestamp` should be an ISO 8601 timestamp, for example
    /// `2026-12-30T11:00:00Z`.
    fn build_update_payload(item: &FeedItem, publication_timestamp: &str) -> MessagePayloadData {
        let mut embed = EmbedBuilder::new()
            .author(Self::DISPLAY_NAME, None, Self::ICON_URL.map(str::to_owned))
            .title(item.item.title().unwrap_or_default().trim())
            .color(Self::EMBED_COLOR)
            .timestamp(publication_timestamp);

        if let Some(url) = Self::article_url(item) {
            embed = embed.url(url);
        }

        if let Some(description) = item.item.description().and_then(Self::format_description) {
            embed = embed.description(description);
        }

        if let Some(image_url) = Self::image_url(item) {
            embed = embed.image(image_url);
        }

        MessagePayload::new().add_embed(embed.build()).build()
    }

    /// Resolves an RSS item link against the feed URL.
    ///
    /// Absolute links are returned as-is. Relative links are resolved against
    /// the feed URL; for example, `article/42` against
    /// `https://example.com/updates/` becomes
    /// `https://example.com/updates/article/42`.
    fn article_url(item: &FeedItem) -> Option<String> {
        let link = item.item.link()?;
        let feed_url =
            reqwest::Url::parse(Self::URL).expect("feed specification URL must be valid");
        match feed_url.join(link) {
            Ok(url) => Some(url.into()),
            Err(error) => {
                tracing::warn!(
                    game = Self::DISPLAY_NAME,
                    link,
                    %error,
                    "Could not resolve article URL"
                );
                None
            }
        }
    }
}
