use crate::game_feed::GameFeed;
use crate::rss_reader::FeedSpec;
use chrono::NaiveDate;
use fluxer_types::embed::ApiEmbed;
use regex::Regex;
use std::sync::LazyLock;

const NEWS_URL_PREFIX: &str = "https://store.steampowered.com/news/app/3308670/";
const SECTION_HEADINGS: &[&str] = &["Time-Limited Events", "Recruitment", "Outfit Boutique"];

static GFL2_HAOPLAY_PATCH_NOTE_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^GIRLS' FRONTLINE 2: EXILIUM\s*(?:\||｜)\s*Update Overview \d{1,2}/\d{1,2}$")
        .expect("the patch-note title regex is valid")
});
static GFL2_DATE_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?P<year>\d{4})/(?P<month>\d{1,2})/(?P<day>\d{1,2})[ \t]+(?P<hour>\d{1,2}):(?P<minute>\d{2})",
    )
    .expect("the GFL2 date-time regex is valid")
});
static GMT_MARKERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[ \t]*\(GMT\+0\)").expect("the GMT marker regex is valid"));

pub(crate) struct GFL2HaoplayFeed;

fn is_patch_note_title(title: &str) -> bool {
    GFL2_HAOPLAY_PATCH_NOTE_TITLE.is_match(title)
}

fn to_adaptive_timestamp(captures: &regex::Captures<'_>) -> Option<String> {
    let year = captures.name("year")?.as_str().parse().ok()?;
    let month = captures.name("month")?.as_str().parse().ok()?;
    let day = captures.name("day")?.as_str().parse().ok()?;
    let hour = captures.name("hour")?.as_str().parse().ok()?;
    let minute = captures.name("minute")?.as_str().parse().ok()?;
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    let date_time = date.and_hms_opt(hour, minute, 0)?;

    Some(format!("<t:{}:f>", date_time.and_utc().timestamp()))
}

fn duration_label(line: &str) -> Option<&str> {
    let detail = line.strip_prefix('▸').unwrap_or(line).trim();
    let label = detail.split_once(':')?.0.trim();
    ["Event Duration", "Duration", "Discount Duration"]
        .iter()
        .any(|known_label| label.eq_ignore_ascii_case(known_label))
        .then_some(detail)
}

fn format_description(markdown: &str) -> String {
    let markdown = GFL2_DATE_TIME.replace_all(markdown, |captures: &regex::Captures<'_>| {
        match to_adaptive_timestamp(&captures) {
            Some(timestamp) => timestamp,
            None => {
                tracing::warn!(
                    date = &captures[0],
                    "Could not convert GFL2 Haoplay date to an adaptive timestamp"
                );
                captures[0].to_owned()
            }
        }
    });
    let markdown = GMT_MARKERS.replace_all(&markdown, "");

    let source_lines = markdown.lines().collect::<Vec<_>>();
    let mut lines = Vec::new();
    let mut in_note_callout = false;
    let mut in_primary_list_item = false;
    let mut index = 0;
    while index < source_lines.len() {
        let line = source_lines[index];
        let line = line.trim();
        if line.is_empty() {
            if in_note_callout {
                index += 1;
                continue;
            }
            if !lines
                .last()
                .is_some_and(|previous: &String| previous.is_empty())
            {
                lines.push(String::new());
            }
            index += 1;
            continue;
        }

        let dashed_line = line.strip_prefix('\\').unwrap_or(line);
        if dashed_line.chars().count() >= 3 && dashed_line.chars().all(|character| character == '-')
        {
            in_primary_list_item = false;
            if !lines
                .last()
                .is_some_and(|previous: &String| previous.is_empty())
            {
                lines.push(String::new());
            }
            index += 1;
            continue;
        }

        if line == "Notes:" {
            in_primary_list_item = false;
            if !in_note_callout {
                lines.push("> [!NOTE]".to_owned());
            }
            in_note_callout = true;
            index += 1;
            continue;
        }

        if let Some(note) = line.strip_prefix('※') {
            in_primary_list_item = false;
            if !in_note_callout {
                lines.push("> [!NOTE]".to_owned());
            }
            lines.push(format!("> {}", note.trim()));
            in_note_callout = true;
            index += 1;
            continue;
        }

        in_note_callout = false;
        let formatted = if let Some(detail) = duration_label(line) {
            let next_line = source_lines.get(index + 1).map(|line| line.trim());
            let prefix = if in_primary_list_item { "  -" } else { "-" };
            if next_line.is_some_and(|line| line.contains("<t:")) {
                index += 1;
                format!("{prefix} **{detail}** {}", next_line.unwrap_or_default())
            } else {
                format!("{prefix} **{detail}**")
            }
        } else if let Some(item) = line.strip_prefix('■') {
            in_primary_list_item = true;
            let item = item.trim();
            if let Some(label) = item
                .strip_prefix('[')
                .and_then(|text| text.strip_suffix(']'))
            {
                format!("- **{}**", label.trim())
            } else {
                format!("- **{item}**")
            }
        } else if let Some(detail) = line.strip_prefix('▸') {
            let prefix = if in_primary_list_item { "  -" } else { "-" };
            format!("{prefix} **{}**", detail.trim())
        } else if SECTION_HEADINGS.contains(&line) {
            in_primary_list_item = false;
            format!("## {line}")
        } else if line == "Custom Skin" {
            in_primary_list_item = false;
            format!("**{line}**")
        } else if in_primary_list_item {
            format!("  {line}")
        } else {
            line.to_owned()
        };
        lines.push(formatted);
        index += 1;
    }

    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

impl FeedSpec for GFL2HaoplayFeed {
    const URL: &'static str = "https://store.steampowered.com/feeds/news/app/3308670/?l=english";

    fn matches(item: &rss::Item) -> bool {
        item.title()
            .is_some_and(|title| is_patch_note_title(title.trim()))
            && item
                .link()
                .is_some_and(|link| link.starts_with(NEWS_URL_PREFIX))
    }
}

impl GameFeed for GFL2HaoplayFeed {
    const DISPLAY_NAME: &'static str = "Girls' Frontline 2: Exilium (Haoplay)";

    const ICON_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/community_assets/images/apps/3308670/ff69d8a226d43a7506be57c24581b9a9c0164880.jpg",
    );

    const EMBED_COLOR: u32 = 0xf26c1c;

    const DEFAULT_IMAGE_URL: Option<&'static str> = Some(
        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/3308670/2e15a9d88df1fc189c04999ce9921db89f853d4a/capsule_616x353_2x.jpg",
    );

    fn decorate_description(description: &str) -> String {
        format_description(description)
    }

    fn matches_update_embed(embed: &ApiEmbed) -> bool {
        embed.url.as_deref().is_some_and(|url| {
            url.starts_with(NEWS_URL_PREFIX)
                && embed.title.as_deref().is_some_and(is_patch_note_title)
        })
    }
}
