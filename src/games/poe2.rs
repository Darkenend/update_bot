use crate::game_feed::GameFeed;
use fluxer_types::embed::ApiEmbed;
use regex::Regex;
use std::sync::LazyLock;

static POE2_PATCH_NOTE_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d\.\d\.\d").expect("the patch-note title regex is valid"));
static POE2_READ_ON_VAALTOOLS_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)<a\b[^>]*\shref\s*=\s*(?:"https://vaal\.tools(?:[/?#][^"]*)?"|'https://vaal\.tools(?:[/?#][^']*)?'|https://vaal\.tools(?:[/?#][^\s>]+)?)[^>]*>\s*Read\s+on\s+vaal\.tools\s*</a\s*>"#,
    )
    .expect("the Vaal read-on link regex is valid")
});
static POE2_ANCHOR_TAGS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)</?a\b[^>]*>").expect("the anchor-tag regex is valid"));

pub(crate) struct POE2Feed;

impl crate::rss_reader::FeedSpec for POE2Feed {
    const URL: &'static str = "https://vaal.tools/patch-notes/rss.xml";

    fn matches(item: &rss::Item) -> bool {
        item.title().is_some_and(is_poe2_patch_note_title)
    }
}

impl GameFeed for POE2Feed {
    const DISPLAY_NAME: &'static str = "Path of Exile 2";
    const ICON_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/2694490/fa8ff2005f65d0cbc7403a5b18ca77c0bbc9d05a.jpg",
    );
    const EMBED_COLOR: u32 = 0xDAC18E;
    const DEFAULT_IMAGE_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/2694490/846a619244ec494aef2d80571c40dc60ce30d67a/capsule_616x353_2x.jpg",
    );

    fn format_description(description: &str) -> Option<String> {
        let description = POE2_READ_ON_VAALTOOLS_LINK.replace_all(&description, "");
        let description = POE2_ANCHOR_TAGS.replace_all(&description, "");
        let markdown = crate::rss_reader::clean_html_to_markdown(&description);
        if markdown.is_empty() {
            return None;
        }
        Some(crate::rss_reader::limit_description_length(&markdown))
    }

    fn matches_update_embed(embed: &ApiEmbed) -> bool {
        embed.title.as_deref().is_some_and(is_poe2_patch_note_title)
            && embed
                .url
                .as_deref()
                .is_some_and(|url| url.starts_with("https://vaal.tools/patch-notes/"))
    }
}

pub(crate) fn is_poe2_patch_note_title(title: &str) -> bool {
    POE2_PATCH_NOTE_TITLE.is_match(title)
}
