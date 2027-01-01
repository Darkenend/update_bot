use crate::game_feed::GameFeed;
use crate::marathon::{self, is_marathon_patch_note_title};
use crate::rss_reader;
use chrono::DateTime;

#[test]
fn matches_versioned_marathon_patch_notes() {
    assert!(is_marathon_patch_note_title("Marathon Update 1.3.0.1"));
    assert!(is_marathon_patch_note_title("Marathon Update 1.3.0"));
}
#[test]
fn rejects_real_feed_update_preview_title() {
    assert!(!is_marathon_patch_note_title(
        "Marathon: Symbiosis Update Preview"
    ));
}

#[test]
fn builds_an_embed_with_the_update_details() {
    let xml = r#"
        <?xml version="1.0" encoding="utf-8" ?>
<rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/" xmlns:atom="http://www.w3.org/2005/Atom">
	<channel>
		<atom:icon>http://www.bungie.net/img/Bungie-Logo-PicLens-white.png</atom:icon>
		<title>Bungie.Net RSS Feed</title>
		<link>http://www.bungie.net/en/rss/News?currentPage=0</link>
		<description>Data from the Bungie.Net News, Forums, Jobs, and other information</description>
		<language>en</language>
		<pubDate>Sun, 27 Dec 2026 18:16:22 GMT</pubDate>
		<docs>http://blogs.law.harvard.edu/tech/rss</docs>
		<generator>BlamDotNet RSS Generator</generator>
		<webMaster>webmaster@bungie.net (Bungie WebMaster)</webMaster>
				<atom:link rel="self" href="http://www.bungie.net:46000/en/Rss/News"></atom:link>
					<atom:link rel="next" href="http://www.bungie.net/en/rss/News?currentPage=1"></atom:link>
					<item>
				<title>Marathon Free Starter Edition Announcement</title>
				<link>/7/en/News/Article/marathon_free_starter_edition_announcement</link>
				<pubDate>Wed, 16 Dec 2026 18:00:00 GMT</pubDate>
				<guid isPermaLink="false">blte7627c06790b215b</guid>
				<description>Launching with Marathon Evolved next March</description>
					<image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt7cd09e0f29dbc37a/6851827ffbb60ea01bbbb8c6/blog_1920x590.jpg</image>
					<mobile_image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt2214b73aeadf177f/68517ee967f58276b7798988/blog_1920x1080.jpg</mobile_image>
			</item>
			<item>
				<title>Marathon Update 1.3.0.1</title>
				<link>/7/en/News/Article/marathon_update_1_3_0_1</link>
				<pubDate>Tue, 15 Dec 2026 17:00:00 GMT</pubDate>
				<guid isPermaLink="false">bltd9af36dd3898aa89</guid>
				<description>The one about holding spacebar in Deathmatch</description>
					<image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt2da9ceda8d899126/69af552377fad000083ddd4a/Front_Page_Banner_1920x590.jpg</image>
					<mobile_image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt526e46856af251e8/69af5523856e0e000832ee88/Front_Page_Mobile_1080x1080.jpg</mobile_image>
			</item>
			<item>
				<title>From Symbiosis to Evolved</title>
				<link>/7/en/News/Article/symbiosis_to_evolved</link>
				<pubDate>Fri, 11 Dec 2026 16:00:00 GMT</pubDate>
				<guid isPermaLink="false">blt6d0502bb955089d0</guid>
				<description>Marching Ahead</description>
					<image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/bltee69d8d88cd9faf6/6b1b5724dbadc9938a817e98/Symbiosis_Post_Blog_1920x1080.jpg</image>
					<mobile_image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt202998c5d85f5bf3/6b1b5724192724c81444b17f/Symbiosis_Post_Blog_1080x1080.jpg</mobile_image>
			</item>
			<item>
				<title>Marathon: Symbiosis Launch Blog</title>
				<link>/7/en/News/Article/marathon_symbiosis_launch_blog</link>
				<pubDate>Tue, 08 Dec 2026 18:00:00 GMT</pubDate>
				<guid isPermaLink="false">blt5a496fcc0ea2196e</guid>
				<description>Marathon&apos;s transformation starts today</description>
					<image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt51751fa8f0f76caa/6b0ec50985e08dc013be63b4/Symbiosis_Launch_Blog_1920x590.jpg</image>
					<mobile_image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt3da6b13a9f686b1f/6b0ec516389323ff92ea390b/Symbiosis_Launch_Blog_1080x1080.jpg</mobile_image>
			</item>
			<item>
				<title>Marathon Update 1.3.0</title>
				<link>/7/en/News/Article/marathon_update_1_3_0</link>
				<pubDate>Tue, 08 Dec 2026 17:00:00 GMT</pubDate>
				<guid isPermaLink="false">blt68b540b7e9fe3c24</guid>
				<description>The one about Symbiosis</description>
					<image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt2da9ceda8d899126/69af552377fad000083ddd4a/Front_Page_Banner_1920x590.jpg</image>
					<mobile_image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt526e46856af251e8/69af5523856e0e000832ee88/Front_Page_Mobile_1080x1080.jpg</mobile_image>
			</item>
			<item>
				<title>Marathon: Symbiosis Update Preview</title>
				<link>/7/en/News/Article/marathon_symbiosys_update_preview</link>
				<pubDate>Thu, 03 Dec 2026 16:00:00 GMT</pubDate>
				<guid isPermaLink="false">blte7f3d1ea33408551</guid>
				<description>Buffs, nerfs, QoL updates, and more</description>
					<image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt35d77342c9eff641/6b0ec5b980e541556c47c3aa/Sandbox_Blog_1920x590.jpg</image>
					<mobile_image>https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt874a72f0af8b1527/6b0ec5cd85e08d6ebbbe63bc/Sandbox_Blog_1080x1080.jpg</mobile_image>
			</item>
        </channel>
    </rss>
    "#;
    let items = rss_reader::parse_feed_items(xml.as_bytes()).expect("valid RSS fixture");
    let updates = rss_reader::filter_feed_items::<marathon::MarathonFeed>(items);
    let expected_updates = [
        (
            "Marathon Update 1.3.0.1",
            "The one about holding spacebar in Deathmatch",
            "Tue, 15 Dec 2026 17:00:00 GMT",
            "https://www.bungie.net/7/en/News/Article/marathon_update_1_3_0_1",
            "https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt2da9ceda8d899126/69af552377fad000083ddd4a/Front_Page_Banner_1920x590.jpg",
        ),
        (
            "Marathon Update 1.3.0",
            "The one about Symbiosis",
            "Tue, 08 Dec 2026 17:00:00 GMT",
            "https://www.bungie.net/7/en/News/Article/marathon_update_1_3_0",
            "https://images.contentstack.io/v3/assets/blte410e3b15535c144/blt2da9ceda8d899126/69af552377fad000083ddd4a/Front_Page_Banner_1920x590.jpg",
        ),
    ];
    assert_eq!(updates.len(), expected_updates.len());

    for (item, (title, description, published, url, image_url)) in
        updates.iter().zip(expected_updates)
    {
        let published_at = DateTime::parse_from_rfc2822(published).unwrap();
        let publication_timestamp = rss_reader::format_embed_timestamp(&published_at);
        let payload = marathon::MarathonFeed::build_update_payload(item, &publication_timestamp);
        let embed = payload
            .embeds
            .expect("payload has an embed")
            .into_iter()
            .next()
            .expect("payload has one embed");

        assert_eq!(embed.title.as_deref(), Some(title));
        assert_eq!(
            embed
                .author
                .as_ref()
                .and_then(|author| author.name.as_deref()),
            Some("Marathon")
        );
        assert_eq!(
            embed
                .author
                .as_ref()
                .and_then(|author| author.icon_url.as_deref()),
            Some(
                "https://shared.fastly.steamstatic.com/community_assets/images/apps/3065800/ac94c44cc0d83393f57578e5a122eac481e68933.jpg"
            )
        );
        assert_eq!(embed.color, Some(0xC2FE0C));
        assert_eq!(
            embed.description.as_deref(),
            Some(format!("*\"{description}\"*").as_str())
        );
        assert_eq!(embed.url.as_deref(), Some(url));
        assert_eq!(
            embed.timestamp.as_deref(),
            Some(publication_timestamp.as_str())
        );
        assert!(embed.footer.is_none());
        assert!(
            embed
                .fields
                .as_deref()
                .unwrap_or_default()
                .iter()
                .all(|field| field.name != "Published")
        );
        assert_eq!(
            embed.image.as_ref().map(|image| image.url.as_str()),
            Some(image_url)
        );
    }
}
