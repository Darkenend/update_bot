use crate::game_feed::GameFeed;
use crate::rss_reader::{self, FeedItem, FeedSpec};
use crate::teamfortress2::TeamFortress2Feed;

const RSS_FIXTURE: &str = r#"
<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated on Wed, 30 Dec 2026 02:56:14 -0800 -->
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <atom:link href="https://www.teamfortress.com/rss.xml" rel="self" type="application/rss+xml" />
    <title>TF2 Official Blog</title>
    <link>https://www.teamfortress.com</link>
    <description><![CDATA[Insight and announcements from the creators of Team Fortress 2]]></description>
    <language>en-us</language>
    <generator>TF2 Blog RSS</generator>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Fixed some map scripts not being able to read certain player information
<li>Updated item_type_name and pickup/drop sounds for many items (community fix from Chickenman)
<li>Updated Boreal Maelstrom Unusual effect to fix an issue with the materials
<li>Updated the Company Gift Unusual effect to fix visibility in bright areas
<li>Updated the Smokey Sombrero to fix RED and BLU paint region inconsistencies
<li>Updated the Captain Kringle to fix a problem with the rigging
<li>Updated the Celestial Aegis, Celestial Dial, and Celestial Gyre Unusual effects to fix position and jitter issues
<li>Updated/Added some tournament medals
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=300785</link>
      <pubDate>Wed, 23 Dec 2026 20:22:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=300785</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Security and stability improvements
<li>Fixed Explosive Headshot working on invulnerable target (community fix from HyperionCoding)
<li>Fixed missing BLU team normal map for Mr. Juice (community fix from Chickenman)
<li>Fixed itemtest freezing the game when adding a cosmetic
<li>Fixed The Freedom Staff's eagle not glowing when crit-boosted (community fix from Chickenman)
<li>Fixed missing material parameter for the Tiny Timber (community fix from Chickenman)
<li>Fixed Disguise Kit / Engineer PDA menu closing when another player's PDA is removed (community fix from cappy)
<li>Fixed inefficient lookup for item definitions by name (community fix from ficool2)
<li>Fixed Permafrost, Sawtooth, Outpost, and Snowbank using the wrong images when voting between maps
<li>Updated Ornamental Orb Unusual effect to fix snow particles on the floor showing up through players
<li>Updated backpack icon for the Fancy Dress Uniform
<li>Updated the Captain Kringle<ul>
<li>Fixed rigging issues
<li>Fixed some clipping issues</ul>
<li>Updated the Jolly Jacket<ul>
<li>Fixed clipping problems
<li>Updated textures to fix blending issues
<li>Updated backpack icon</ul>
<li>Updated the Chimney Kickers<ul>
<li>Updated rigging to fix a problem with the Demoman
<li>Updated textures to fix blending issues
<li>Updated backpack icon</ul>
<li>Updated cp_outpost<ul>
<li>Blocked a sightline around A
<li>Adjusted routing around B
<li>Fixed some stuck spots
<li>Clipping and lighting improvements</ul>
<li>Updated cp_metalworks<ul>
<li>Added an updated navmesh. Bots should path properly out of the updated forward spawn. 
<li>Fixed engineers being able to build in certain forward spawns
<li>Turned the collision off on certain pipes in the garage connector between middle and second
<li>Adjusted certain ramps to not have gaps or collision issues</ul>
<li>Updated pl_redwood<ul>
<li>Fixed zipline sounds playing indefinitely in some cases
<li>Fixed some unintended lines of sight
<li>Visual fixes and adjustments</ul>
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=299505</link>
      <pubDate>Wed, 16 Dec 2026 01:39:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=299505</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Security and stability improvements
<li>Updated the Celestial Aegis, Celestial Dial, and Celestial Gyre Unusual effects to fix position and jittering issues
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=298873</link>
      <pubDate>Fri, 11 Dec 2026 23:29:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=298873</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Fixed the Adjust Unusual slider also affecting the smoke effect for cosmetics
<li>Fixed Festivizer weapons appearing RED for BLU team in class select, player hud, and other areas (community fix from Piogre)
<li>Updated the Patriots Legacy<ul>
<li>Adjusted phong setting
<li>Updated backpack icon</ul>
<li>Updated the Bomber Commander<ul>
<li>Fixed issues with textues
<li>Upated rigging and LODs
<li>Updated backpack icon</ul>
<li>Updated pd_nutcracker<ul>
<li>Nutcracker's Voicelines start a few seconds later to avoid getting cut off by the announcer
<li>Fixed an area portal window fading out at a short distance to stop players hiding behind it
<li>Improved clipping</ul>
<li>Updated pl_permafrost<ul>
<li>Fixed an exploit allowing Engineers to build out of bounds near Point B and in a few other spots
<li>Increased fade distances on several tree and payload track models to prevent them from disappearing prematurely
<li>Balanced respawn wave times for both teams
<li>Added a missing func_respawnroomvisualizer to BLU's second spawn
<li>Adjusted sunlight and ambient shadow lighting to reduce the yellow tint
<li>Removed unnecessary cover on the stairs inside the small wooden building near Point B
<li>Minor lighting adjustments in several areas</ul>
<li>Updated pl_sawtooth<ul>
<li>Fixed tree models using an outdated version
<li>Fixed a spot the cart could get players stuck in around the D underground area
<li>Fixed a spot in BLU's last spawn where players could build
<li>Added door that unlocks after C capture, that prevents RED Snipers from standing in the dumping shack
<li>3d skybox improvements
<li>Clipping, detailing and level geometry improvements</ul>
<li>Updated koth_fjord<ul>
<li>Engineers can no longer build inside the spawn
<li>Adjusted respawn waves
<li>Blocked certain sightlines
<li>Minor visual changes</ul>
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=298588</link>
      <pubDate>Thu, 10 Dec 2026 22:49:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=298588</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Fixed PDA and Sapper Festivizer models not drawing in the loadout screen (community fix from Piogre)
<li>Fixed not being able to throw a Festivized Flying Guillotine
<li>Fixed missing Pyro sounds for Taunt: No Sweat!
<li>Fixed sound timing issue for Heavy's Taunt: No Sweat!
<li>Updated the Knight's Oath to fix clipping problems
<li>Updated the Permafrost Parka to fix clipping problems
</ul>]]></description>
      <link>https://www.teamfortress.com/post.php?id=298269</link>
      <pubDate>Wed, 09 Dec 2026 22:17:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=298269</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Security fixes for Mann vs. Machine
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=298076</link>
      <pubDate>Wed, 09 Dec 2026 00:34:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=298076</guid>
    </item>
  </channel>
</rss>
"#;

#[test]
fn filters_tf2_feed_items() {
    let items = rss_reader::parse_feed_items(RSS_FIXTURE.as_bytes()).expect("valid RSS fixture");
    let updates = rss_reader::filter_feed_items::<TeamFortress2Feed>(items);

    assert_eq!(updates.len(), 6);
    assert!(
        updates
            .iter()
            .all(|update| update.item.title() == Some("Team Fortress 2 Update Released"))
    );
}

#[test]
fn rejects_tf2_feed_items_without_a_title_or_link() {
    let mut missing_title = rss::Item::default();
    missing_title.set_title("  ".to_owned());
    missing_title.set_link("https://www.teamfortress.com/post.php?id=1".to_owned());
    assert!(!TeamFortress2Feed::matches(&missing_title));

    let mut missing_link = rss::Item::default();
    missing_link.set_title("Team Fortress 2 Update Released".to_owned());
    assert!(!TeamFortress2Feed::matches(&missing_link));

    let mut wrong_domain = rss::Item::default();
    wrong_domain.set_title("Team Fortress 2 Update Released".to_owned());
    wrong_domain.set_link("https://example.com/post.php?id=1".to_owned());
    assert!(!TeamFortress2Feed::matches(&wrong_domain));
}

#[test]
fn builds_an_embed_with_the_update_details_and_default_image() {
    let items = rss_reader::parse_feed_items(RSS_FIXTURE.as_bytes()).expect("valid RSS fixture");
    let updates = rss_reader::filter_feed_items::<TeamFortress2Feed>(items);
    let update = updates
        .first()
        .expect("fixture contains TF2 patch announcements");
    let publication_date =
        rss_reader::parse_feed_item_date(&update.item).expect("valid publication date");
    let timestamp = rss_reader::format_embed_timestamp(&publication_date);

    assert_eq!(
        TeamFortress2Feed::article_url(update).as_deref(),
        Some("https://www.teamfortress.com/post.php?id=300785")
    );

    let payload = TeamFortress2Feed::build_update_payload(update, &timestamp);
    let embed = payload
        .embeds
        .expect("payload has an embed")
        .into_iter()
        .next()
        .expect("payload has one embed");

    assert_eq!(
        embed.title.as_deref(),
        Some("Team Fortress 2 Update Released")
    );
    assert_eq!(
        embed
            .author
            .as_ref()
            .and_then(|author| author.name.as_deref()),
        Some("Team Fortress 2")
    );
    assert_eq!(
        embed
            .author
            .as_ref()
            .and_then(|author| author.icon_url.as_deref()),
        Some(
            "https://shared.fastly.steamstatic.com/community_assets/images/apps/440/f568912870a4684f9ec76277a1a404dda6bab213.jpg"
        )
    );
    assert_eq!(embed.color, Some(0x24201B));
    let description = embed
        .description
        .as_deref()
        .expect("embed has a description");
    assert!(!description.contains('<'));
    assert!(description.contains("An update to Team Fortress 2 has been released."));
    assert!(
        description
            .contains("Fixed some map scripts not being able to read certain player information")
    );
    assert_eq!(
        embed.url.as_deref(),
        Some("https://www.teamfortress.com/post.php?id=300785")
    );
    assert_eq!(
        embed.image.as_ref().map(|image| image.url.as_str()),
        Some(
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/440/capsule_616x353.jpg"
        )
    );
    assert_eq!(embed.timestamp.as_deref(), Some(timestamp.as_str()));
    assert!(TeamFortress2Feed::matches_update_embed(&embed));

    let mut unrelated_embed = embed.clone();
    unrelated_embed.url = Some("https://store.steampowered.com/news/app/1422450/".to_owned());
    assert!(!TeamFortress2Feed::matches_update_embed(&unrelated_embed));
}

#[test]
fn prefers_an_rss_image_over_the_default_image() {
    let feed_item = FeedItem {
        item: rss::Item::default(),
        image_url: Some("https://example.com/update-image.jpg".to_owned()),
    };

    assert_eq!(
        TeamFortress2Feed::image_url(&feed_item).as_deref(),
        Some("https://example.com/update-image.jpg")
    );
}
