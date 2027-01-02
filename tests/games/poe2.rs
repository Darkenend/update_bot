use super::{game_feed::GameFeed, poe2::POE2Feed};

const RSS_FIXTURE: &str = r#"
<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel>
<title>vaal.tools PoE2 Patch Notes and News</title><link>https://vaal.tools/patch-notes/</link>
<description>Official Path of Exile 2 patch notes, content updates, hotfixes and news.</description>
<language>en-us</language><atom:link href="https://vaal.tools/patch-notes/rss.xml" rel="self" type="application/rss+xml" />
<lastBuildDate>Sat, 02 Jan 2027 03:49:31 GMT</lastBuildDate>
<item><title>1.0.1 Hotfix 10</title><link>https://vaal.tools/patch-notes/1-0-1-hotfix-10/</link><guid isPermaLink="false">vaal.tools/patch-notes/community-39171</guid><pubDate>Sat, 02 Jan 2027 03:49:31 GMT</pubDate><category>hotfix</category><description><![CDATA[Reduced the bonuses enemy troops receive from Veteran or Elite status. The client will display this still has 50%/100% more Damage and Life but for enemies it is now actually 5/10% more. Enemy Veteran and Elite status isn't accounted for in the displayed Enemy <a href="https://vaal.tools/mechanics/power" class="mech-link">Power</a> when running a Mission. This would result in the enemy armies often having a lot more <a href="https://vaal.tools/mechanics/power" class="mech-link">power</a> than displayed which would cause players to lose a lot more frequently than expected when bringing an equivalent army size.<p><a href="https://vaal.tools/patch-notes/1-0-1-hotfix-10/">Read on vaal.tools</a></p>]]></description></item>
<item><title>1.0.1 Hotfix 9</title><link>https://vaal.tools/patch-notes/1-0-1-hotfix-9/</link><guid isPermaLink="false">vaal.tools/patch-notes/community-36526</guid><pubDate>Thu, 31 Dec 2026 03:29:10 GMT</pubDate><category>hotfix</category><description><![CDATA[The Execratus Poleaxe unit now has 80% chance to Revive if slain during a Battle (from 100%). This unit allows armies to scale infinitely and diminishes the integrity of the Castle War mechanic. Further changes will be coming to this unit alongside more Conquerors Endgame Balance improvements in an upcoming patch.<p><a href="https://vaal.tools/patch-notes/1-0-1-hotfix-9/">Read on vaal.tools</a></p>]]></description></item>
</channel></rss>
"#;

#[test]
fn removes_all_links_from_descriptions_but_keeps_their_text() {
    let channel = rss::Channel::read_from(RSS_FIXTURE.as_bytes()).unwrap();
    let description = channel.items()[0].description().unwrap();
    let formatted = POE2Feed::format_description(description).unwrap();

    assert!(!formatted.contains("vaal.tools/mechanics"));
    assert!(formatted.contains("Power"));
    assert!(formatted.contains("power"));
}

#[test]
fn removes_non_vaal_links_but_keeps_their_text() {
    let description = r#"<p>See <a href="https://example.com/guide">the guide</a>.</p>"#;

    let formatted = POE2Feed::format_description(description).unwrap();

    assert_eq!(formatted, "See the guide.");
}

#[test]
fn removes_the_trailing_read_on_vaal_tools_link() {
    let description = r#"
        <p>Patch details.</p>
        <a href="https://vaal.tools/patch-notes/news-19932/">Read on vaal.tools</a>
    "#;

    let formatted = POE2Feed::format_description(description).unwrap();

    assert_eq!(formatted, "Patch details.");
}
