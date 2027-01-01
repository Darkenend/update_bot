//! RSS fetching, parsing, filtering, and shared update-text/date helpers.

use chrono::{DateTime, FixedOffset, SecondsFormat, Utc};
use regex::Regex;
use std::error::Error;
use std::sync::LazyLock;

/// Maximum description length accepted by the embed service.
pub(crate) const MAX_DESCRIPTION_CHARS: usize = 4096;
/// Replacement text used when a cleaned description exceeds the embed limit.
pub(crate) const LONG_DESCRIPTION_NOTICE: &str = "You can read more about it on the update link!";

static EMPTY_MARKDOWN_LINKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[\s*\]\(https?://[^)\s]*\)").expect("the empty Markdown link regex is valid")
});
static BOLD_HEADING_BREAKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^(\*\*[^*\r\n]+\*\*)([ \t]*(?:\r?\n|[ \t]+))(\S)")
        .expect("the bold-heading regex is valid")
});
static TRAILING_LINE_WHITESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[ \t]+\r?\n").expect("the line-whitespace regex is valid"));
static EXCESS_BLANK_LINES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\n{3,}").expect("the blank-line regex is valid"));

/// An RSS item together with an optional image extracted from its XML.
pub(crate) struct FeedItem {
    /// The parsed item from the RSS channel.
    pub(crate) item: rss::Item,
    /// The item's optional RSS image URL.
    pub(crate) image_url: Option<String>,
}

/// Converts HTML to normalized Markdown suitable for an update embed.
///
/// Empty Markdown links and excess blank lines are removed, and bold headings
/// are separated from following text where appropriate.
pub(crate) fn clean_html_to_markdown(html: &str) -> String {
    let markdown = html2md::parse_html(html);
    let markdown = EMPTY_MARKDOWN_LINKS.replace_all(&markdown, "");
    let markdown = BOLD_HEADING_BREAKS.replace_all(&markdown, |captures: &regex::Captures<'_>| {
        let heading = &captures[1];
        if captures[2].contains('\n') || is_uppercase_heading(heading) {
            format!("{heading}\n\n{}", &captures[3])
        } else {
            captures[0].to_owned()
        }
    });
    let markdown = TRAILING_LINE_WHITESPACE.replace_all(&markdown, "\n");
    let markdown = EXCESS_BLANK_LINES.replace_all(&markdown, "\n\n");
    markdown.trim().to_owned()
}

/// Replaces an over-limit description with [`LONG_DESCRIPTION_NOTICE`].
pub(crate) fn limit_description_length(description: &str) -> String {
    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        LONG_DESCRIPTION_NOTICE.to_owned()
    } else {
        description.to_owned()
    }
}

/// Returns whether a bold Markdown heading consists only of uppercase letters.
fn is_uppercase_heading(markdown: &str) -> bool {
    let mut letters = markdown
        .trim_matches('*')
        .chars()
        .filter(|character| character.is_alphabetic());
    letters.next().is_some_and(|first| {
        first.is_uppercase() && letters.all(|character| character.is_uppercase())
    })
}

/// Defines the source URL and item-matching rule for an RSS feed.
pub(crate) trait FeedSpec {
    /// URL used to retrieve the RSS document.
    const URL: &'static str;

    /// Returns whether a parsed RSS item should be treated as an update.
    fn matches(item: &rss::Item) -> bool;
}

/// Returns whether `date` is later than `previous_date`, or whether no prior
/// date exists.
pub(crate) fn is_newer_than(
    date: &DateTime<FixedOffset>,
    previous_date: Option<&DateTime<FixedOffset>>,
) -> bool {
    previous_date.is_none_or(|previous_date| compare_dates(date, previous_date).is_gt())
}

/// Compares two publication dates as instants.
pub(crate) fn compare_dates(
    left: &DateTime<FixedOffset>,
    right: &DateTime<FixedOffset>,
) -> std::cmp::Ordering {
    left.cmp(right)
}

/// Formats a publication date as an ISO 8601 UTC timestamp.
pub(crate) fn format_embed_timestamp(date: &DateTime<FixedOffset>) -> String {
    date.with_timezone(&Utc)
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Parses an RFC 2822 or RFC 3339 date string.
///
/// # Errors
///
/// Returns an error if the input matches neither supported date format.
pub(crate) fn parse_date(
    text: &str,
) -> Result<DateTime<FixedOffset>, Box<dyn Error + Send + Sync>> {
    DateTime::parse_from_rfc2822(text)
        .or_else(|_| DateTime::parse_from_rfc3339(text))
        .map_err(Into::into)
}

/// Parses the publication date from an RSS item.
///
/// # Errors
///
/// Returns an error if the item has no publication date or its date is invalid.
pub(crate) fn parse_feed_item_date(
    item: &rss::Item,
) -> Result<DateTime<FixedOffset>, Box<dyn Error + Send + Sync>> {
    let published = item
        .pub_date()
        .ok_or_else(|| std::io::Error::other("RSS update has no publication date"))?;
    parse_date(published)
}

/// Parses an embed's native publication timestamp, if one is present.
///
/// # Errors
///
/// Returns an error if the timestamp is present but invalid.
pub(crate) fn parse_embed_publication_date(
    embed: &fluxer_types::embed::ApiEmbed,
) -> Result<Option<DateTime<FixedOffset>>, Box<dyn Error + Send + Sync>> {
    embed.timestamp.as_deref().map(parse_date).transpose()
}

/// Fetches and parses the feed at [`FeedSpec::URL`], retaining matching items.
///
/// # Errors
///
/// Returns an error if the request, response, or RSS document is invalid.
pub(crate) async fn fetch_feed<F: FeedSpec>() -> Result<Vec<FeedItem>, Box<dyn Error + Send + Sync>>
{
    let items = fetch_feed_items(F::URL).await?;
    Ok(filter_feed_items::<F>(items))
}

/// Removes items that do not satisfy the feed's [`FeedSpec::matches`] rule.
pub(crate) fn filter_feed_items<F: FeedSpec>(items: Vec<FeedItem>) -> Vec<FeedItem> {
    items
        .into_iter()
        .filter(|item| F::matches(&item.item))
        .collect()
}

/// Fetches an RSS document from `url` and parses its items and image URLs.
///
/// # Errors
///
/// Returns an error if the request fails, the server returns an unsuccessful
/// status, or the response cannot be parsed as RSS.
pub(crate) async fn fetch_feed_items(
    url: &str,
) -> Result<Vec<FeedItem>, Box<dyn Error + Send + Sync>> {
    let response = reqwest::get(url).await?.error_for_status()?;
    let body = response.bytes().await?;
    parse_feed_items(&body)
}

/// Parses RSS XML and associates each item with its optional image URL.
///
/// # Errors
///
/// Returns an error if the XML is malformed or the extracted image count does
/// not match the number of parsed items.
pub(crate) fn parse_feed_items(xml: &[u8]) -> Result<Vec<FeedItem>, Box<dyn Error + Send + Sync>> {
    let feed = rss::Channel::read_from(xml)?;
    let image_urls = extract_item_images(xml)?;
    if image_urls.len() != feed.items().len() {
        return Err(std::io::Error::other(
            "RSS item image count does not match the parsed item count",
        )
        .into());
    }

    Ok(feed
        .items()
        .iter()
        .cloned()
        .zip(image_urls)
        .map(|(item, image_url)| {
            let image_url = image_url.or_else(|| {
                item.enclosure()
                    .filter(|enclosure| enclosure.mime_type().starts_with("image/"))
                    .map(|enclosure| enclosure.url().to_owned())
            });
            FeedItem { item, image_url }
        })
        .collect())
}

/// Extracts image URLs associated with RSS `<item>` elements.
fn extract_item_images(xml: &[u8]) -> Result<Vec<Option<String>>, Box<dyn Error + Send + Sync>> {
    let mut reader = quick_xml::Reader::from_reader(xml);
    reader.config_mut().trim_text(true);

    let mut buffer = Vec::new();
    let mut images = Vec::new();
    let mut in_item = false;
    let mut image_url = None;

    loop {
        match reader.read_event_into(&mut buffer)? {
            quick_xml::events::Event::Start(element) => {
                let name = element.local_name();
                if !in_item && name.as_ref() == b"item" {
                    in_item = true;
                    image_url = None;
                } else if in_item && name.as_ref() == b"image" {
                    let text = reader
                        .read_text(quick_xml::name::QName(b"image"))?
                        .decode()?;
                    let text = quick_xml::escape::unescape(&text)?.trim().to_owned();
                    if !text.is_empty() {
                        image_url = Some(text);
                    }
                }
            }
            quick_xml::events::Event::Empty(element)
                if element.local_name().as_ref() == b"item" =>
            {
                images.push(None);
            }
            quick_xml::events::Event::End(element)
                if in_item && element.local_name().as_ref() == b"item" =>
            {
                images.push(image_url.take());
                in_item = false;
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }

    Ok(images)
}
