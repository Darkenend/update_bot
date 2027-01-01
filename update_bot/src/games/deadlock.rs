use crate::game_feed::{self, GameFeed};
use crate::rss_reader::{self, FeedItem, FeedSpec};
use fluxer_types::embed::ApiEmbed;
use regex::Regex;
use std::sync::LazyLock;

const NEWS_URL_PREFIX: &str = "https://store.steampowered.com/news/app/1422450/view/";

static FALLBACK_IMAGE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<img\b[^>]*\bdata-fallback-src\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s>]+))"#)
        .expect("the fallback image regex is valid")
});
static HTML_IMAGES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<img\b[^>]*>").expect("the HTML image regex is valid"));

pub(crate) struct DeadlockFeed;

impl FeedSpec for DeadlockFeed {
    const URL: &'static str =
        "https://store.steampowered.com/feeds/news/app/1422450/?cc=EN&l=english";

    fn matches(item: &rss::Item) -> bool {
        item.title().is_some_and(|title| !title.trim().is_empty())
            && item
                .link()
                .is_some_and(|link| link.starts_with(NEWS_URL_PREFIX))
    }
}

impl GameFeed for DeadlockFeed {
    const DISPLAY_NAME: &'static str = "Deadlock";
    const ICON_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/1422450/f6da1420a173324d49bcd470fa3eee781ad0fa5e.jpg",
    );
    const EMBED_COLOR: u32 = 0x3F5D4D;
    const DEFAULT_IMAGE_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1422450/bb234ef2fd0409fffbd0e0d0c470c05167d18535/capsule_616x353_2x.jpg",
    );

    fn matches_update_embed(embed: &ApiEmbed) -> bool {
        embed
            .url
            .as_deref()
            .is_some_and(|url| url.starts_with(NEWS_URL_PREFIX))
    }

    fn format_description(description: &str) -> Option<String> {
        let description = HTML_IMAGES.replace_all(description, "");
        let description = rss_reader::clean_html_to_markdown(&description);
        let description = game_feed::remove_steam_linkfilter(&description);
        let description = description.trim();

        if description.is_empty() {
            return None;
        }

        Some(rss_reader::limit_description_length(description))
    }

    fn preferred_image_url(item: &FeedItem) -> Option<String> {
        item.item
            .description()
            .and_then(extract_fallback_image_url)
            .map(str::to_owned)
    }
}

fn extract_fallback_image_url(description: &str) -> Option<&str> {
    let captures = FALLBACK_IMAGE_URL.captures(description)?;
    captures
        .get(1)
        .or_else(|| captures.get(2))
        .or_else(|| captures.get(3))
        .map(|capture| capture.as_str())
}
