use crate::game_feed::GameFeed;
use fluxer_types::embed::ApiEmbed;
use regex::Regex;
use std::sync::LazyLock;

static MARATHON_PATCH_NOTE_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Marathon Update \d\.\d\.\d(\.\d)?$").expect("the patch-note title regex is valid")
});

pub(crate) struct MarathonFeed;

impl crate::rss_reader::FeedSpec for MarathonFeed {
    const URL: &'static str = "https://www.bungie.net/en/Rss/News";

    fn matches(item: &rss::Item) -> bool {
        item.title().is_some_and(is_marathon_patch_note_title)
    }
}

impl GameFeed for MarathonFeed {
    const DISPLAY_NAME: &'static str = "Marathon";
    const ICON_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/3065800/ac94c44cc0d83393f57578e5a122eac481e68933.jpg",
    );
    const EMBED_COLOR: u32 = 0xC2FE0C;
    const DEFAULT_IMAGE_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/3065800/428cf02ab41c1fb89ff3cb1d4fd20df5f7bb8fda/capsule_616x353_2x.jpg",
    );

    fn matches_update_embed(embed: &ApiEmbed) -> bool {
        embed
            .title
            .as_deref()
            .is_some_and(is_marathon_patch_note_title)
            && embed
                .url
                .as_deref()
                .is_some_and(|url| url.starts_with("https://www.bungie.net/7/en/News/Article/"))
    }

    fn decorate_description(description: &str) -> String {
        format!("*\"{description}\"*")
    }
}

pub(crate) fn is_marathon_patch_note_title(title: &str) -> bool {
    MARATHON_PATCH_NOTE_TITLE.is_match(title)
}
