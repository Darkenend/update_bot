use crate::game_feed::GameFeed;
use crate::rss_reader::FeedSpec;

const PATCH_ANNOUNCEMENT_TITLE: &str = "Team Fortress 2 Update Released";
const BLOG_URL_PREFIX: &str = "https://www.teamfortress.com/";

pub(crate) struct TeamFortress2Feed;

impl FeedSpec for TeamFortress2Feed {
    const URL: &'static str = "https://www.teamfortress.com/rss.xml";

    fn matches(item: &rss::Item) -> bool {
        item.title()
            .is_some_and(|title| title.trim() == PATCH_ANNOUNCEMENT_TITLE)
            && item
                .link()
                .is_some_and(|link| link.starts_with(BLOG_URL_PREFIX))
    }
}

impl GameFeed for TeamFortress2Feed {
    const DEFAULT_IMAGE_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/440/capsule_616x353.jpg",
    );
    const DISPLAY_NAME: &'static str = "Team Fortress 2";
    const EMBED_COLOR: u32 = 0x24201B;
    const ICON_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/440/f568912870a4684f9ec76277a1a404dda6bab213.jpg",
    );

    fn matches_update_embed(embed: &fluxer_types::ApiEmbed) -> bool {
        embed.title.as_deref() == Some(PATCH_ANNOUNCEMENT_TITLE)
            && embed
                .url
                .as_deref()
                .is_some_and(|link| link.starts_with(BLOG_URL_PREFIX))
    }
}
