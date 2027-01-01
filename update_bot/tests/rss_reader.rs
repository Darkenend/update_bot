#[allow(dead_code)]
#[path = "../src/rss_reader.rs"]
mod rss_reader;

use fluxer_types::embed::{ApiEmbed, ApiEmbedField, ApiEmbedFooter};

#[test]
fn cleans_html_to_markdown_for_rss_descriptions() {
    assert_eq!(
        rss_reader::clean_html_to_markdown(
            "<p>Short update</p><p><b>Second line</b> with <a href=\"https://example.com\">a link</a></p>"
        ),
        "Short update\n\n**Second line** with [a link](https://example.com)"
    );
    assert_eq!(
        rss_reader::clean_html_to_markdown("<p><b>HEADING</b> Body text</p>"),
        "**HEADING**\n\nBody text"
    );
    assert_eq!(
        rss_reader::clean_html_to_markdown("<p><b>Heading</b><br>Body text</p>"),
        "**Heading**\n\nBody text"
    );
    assert_eq!(
        rss_reader::clean_html_to_markdown("Dear Commanders, <br>Update details<br>"),
        "Dear Commanders,\nUpdate details"
    );
}

#[test]
fn enforces_the_shared_embed_description_limit() {
    let at_limit = "x".repeat(rss_reader::MAX_DESCRIPTION_CHARS);
    assert_eq!(rss_reader::limit_description_length(&at_limit), at_limit);

    let over_limit = "x".repeat(rss_reader::MAX_DESCRIPTION_CHARS + 1);
    assert_eq!(
        rss_reader::limit_description_length(&over_limit),
        rss_reader::LONG_DESCRIPTION_NOTICE
    );
}

fn embed_with_date(
    timestamp: Option<&str>,
    footer: Option<&str>,
    fields: Option<Vec<ApiEmbedField>>,
) -> ApiEmbed {
    ApiEmbed {
        kind: None,
        url: None,
        title: None,
        color: None,
        timestamp: timestamp.map(str::to_owned),
        description: None,
        author: None,
        image: None,
        thumbnail: None,
        footer: footer.map(|text| ApiEmbedFooter {
            text: text.to_owned(),
            icon_url: None,
            proxy_icon_url: None,
        }),
        fields,
        provider: None,
        video: None,
        audio: None,
        nsfw: None,
        children: None,
    }
}

#[test]
fn formats_and_parses_publication_dates() {
    let date = rss_reader::parse_date("Tue, 15 Dec 2026 17:00:00 GMT").unwrap();
    let timestamp = rss_reader::format_embed_timestamp(&date);
    let offset_date = rss_reader::parse_date("Tue, 15 Dec 2026 18:00:00 +0100").unwrap();

    assert_eq!(date.timestamp(), 1_797_354_000);
    assert_eq!(timestamp, "2026-12-15T17:00:00Z");
    assert_eq!(rss_reader::format_embed_timestamp(&offset_date), timestamp);
    assert_eq!(rss_reader::parse_date(&timestamp).unwrap(), date);
}

#[test]
fn compares_publication_dates() {
    let previous = rss_reader::parse_date("Tue, 08 Dec 2026 17:00:00 GMT").unwrap();
    let newer = rss_reader::parse_date("Tue, 15 Dec 2026 17:00:00 GMT").unwrap();

    assert!(rss_reader::is_newer_than(&newer, None));
    assert!(rss_reader::is_newer_than(&newer, Some(&previous)));
    assert!(!rss_reader::is_newer_than(&previous, Some(&previous)));
    assert!(!rss_reader::is_newer_than(&previous, Some(&newer)));
}

#[test]
fn reads_native_embed_timestamp_only() {
    let expected = rss_reader::parse_date("Tue, 15 Dec 2026 17:00:00 GMT").unwrap();
    let legacy_field = ApiEmbedField {
        name: "Published".to_owned(),
        value: "Tue, 15 Dec 2026 17:00:00 GMT".to_owned(),
        inline: Some(true),
    };

    assert_eq!(
        rss_reader::parse_embed_publication_date(&embed_with_date(
            Some("2026-12-15T17:00:00Z"),
            None,
            None
        ))
        .unwrap(),
        Some(expected.clone())
    );
    assert_eq!(
        rss_reader::parse_embed_publication_date(&embed_with_date(
            None,
            Some("Published: <t:1797354000:f>"),
            None
        ))
        .unwrap(),
        None
    );
    assert_eq!(
        rss_reader::parse_embed_publication_date(&embed_with_date(
            None,
            None,
            Some(vec![legacy_field])
        ))
        .unwrap(),
        None
    );
    assert!(rss_reader::parse_date("<t:1797354000:f>").is_err());
}
