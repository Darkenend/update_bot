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
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<br>
<b>Happy Smissmas 2026!</b>
<ul>
<li>All players who play TF2 during the event will receive a Stuffed Stocking as a gift! Stockings contain goodies for good little Mercenaries.
<li>Featuring 5 new community maps: Permafrost, Sawtooth, Outpost, Fjord, and Snowbank
<li>Added the Winter 2026 Cosmetic Case<ul>
<li>Contains 23 new community-contributed items
<li>The Festivizer can be found as a bonus drop when opening the case</ul>
<li>Added 3 new community-contributed taunts to the Mann Co. Store<ul>
<li>Taunt: No Sweat!
<li>Taunt: Tex Support
<li>Taunt: Get Well Soon</ul>
<li>Added 16 new community-created Unusual effects<ul>
<li>7 new effects for Unusual hats
<li>9 new effects for Unusual taunts</ul>
<li>Added lots of weapons to the list that can be Festivized (community-created changes!)
<li>All cosmetic and taunt cases will grant Smissmas 2026 Unusual effects instead of their normal Unusual effects during the event. This does not include crates.
<li>Mann Co. Store winter sale!
<li>Smissmas runs through January 7th, 2027
</ul>
<b>General</b>
<ul>
<li>Security and stability improvements
<li>Added Festivizer Support for weapons that change their models (community fix from Piogre)
<li>Added support to "Inspect Item" from Backpack for Sappers, Construction PDA, Disguise (community fix from Piogre)
<li>Fixed missing BLU skin for the Bird's Eye Viewer
<li>Fixed client crash related to the Scout's Grand Slam taunt attack (community fix from fooberticus)
<li>Fixed Exorcism not working properly for the Stickybomb launcher and Ullapool Caber's explosion kills (community fix from FrozenDragon)
<li>Fixed jiggle bone inconsistency for the Florida LAN 2014 medals (community fix from Chickenman)
<li>Fixed missing smoke effect for The Bolted Bombardier, The Scoper's Smoke, The Horned Honcho, and Minnesota Slick items (community fix from Chickenman)
<li>Fixed inconsistent VMT parameters for The Finder's Fee and The Holiday Headcase (community fix from DiskIntegrity)
<li>Fixed inconsistent VMT parameters for BLU team zombie Demoman (community fix from Chickenman)
<li>Fixed The Holiday Punch's VMTs lacking support for crit & minicrit glows (community fix from Whurrhurr)
<li>Fixed the Voodoo-Cursed Spy Soul eyes not glowing when the player is Ãœbercharged
<li>Fixed Strangle Wrangler not tracking Dominations
<li>Fixed the "Health" material proxy not working on cosmetics
<li>Fixed Festivizer not attaching to jigglebones correctly in Loadout screen and other UI contexts (community fix from Piogre)
<li>Fixed team color of attachments and Ãœbersaw vial in inventory inspect and backpack icons (community fix from Piogre)
<li>Fixed Lollichop being invisible to players not using Pyrovision (community fix from Piogre)
<li>Fixed Half-Zatoichi being invisible when held by disguised Spy (community fix from Piogre)
<li>Fixed Demoman using the wrong animations for the Half-Zatoichi in the Loadout screen and other UI contexts (community fix from Piogre)
<li>Fixed some original Festivize weapons not displaying properly when inspecting them (community fix from Piogre)
<li>Fixed Beach Ball temporarily going invisible when shot at (community fix from Joey)
<li>Fixed some projectiles not pushing the Beach Ball when colliding with it
<li>Updated Beach Ball collision to be an actual sphere
<li>Updated item_type_name and pickup/drop sounds for many items (community fix from Chickenman)
<li>Updated backpack image for the Stahlhelm
<li>Updated the Frantic Spooker, Frightened Poltergeist, and Energetic Haunter Unusual effects to fix a parenting issue
<li>Updated equip_region for Archimedes, Mecha-Medes, Archimedes the Undying, and Santarchimedes (community fix from DiskIntegrity)
<li>Updated/Added some tournament medals
<li>Updated some default settings<ul>
<li>Raised default FOV from 75 to 90
<li>Enabled hit and kill sound effects
<li>Enabled the bell when Sniper's charge reaches full
<li>Default Medi Gun to toggle instead of hold down</ul>
<li>Updated cp_gravelpit_snowy<ul>
<li>Restructured events
<li>Removed unnecessary files</ul>
</ul>]]></description>
      <link>https://www.teamfortress.com/post.php?id=297840</link>
      <pubDate>Tue, 08 Dec 2026 23:35:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=297840</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Fixed clients not respawning when killed
</ul>]]></description>
      <link>https://www.teamfortress.com/post.php?id=295560</link>
      <pubDate>Thu, 26 Nov 2026 02:57:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=295560</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>For mod developers: Updated Rubikon
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=295555</link>
      <pubDate>Thu, 26 Nov 2026 01:09:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=295555</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Security and stability improvements
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=293917</link>
      <pubDate>Mon, 23 Nov 2026 22:35:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=293917</guid>
    </item>
    <item>
      <title>Jump Fortress Jump4Charity</title>
      <description><![CDATA[ <a href="https://twitch.tv/jumpfortress" target="_blank"><img src="https://shared.fastly.steamstatic.com/store_item_assets/steam/news/294850/5267ffd84cd8205231732f874e014343442014a1.jpg?t=1795224460"></a><br><br>

<p>For the past few years, the Jump Fortress crew have hosted rocket and sticky jumping tournaments, and they're proud to announce their very own charity event in support of <a href="https://www.doctorswithoutborders.org/" target="_blank"><b>Doctors Without Borders</b></a>!</p><br>

<p><b>Jump4Charity</b> will take place over two days, November 27th (08:30pm CET) and 28th (08:30pm CET), featuring a variety of segments, donation goals, and special guest appearances! Best of all, <b>100% of all donations will go directly to Doctors Without Borders</b> through the <a href="https://events.doctorswithoutborders.org/campaigns/Jump-Fortress-DWB-event" target="_blank">official Jump4Charity donation page</a> on their portal.</p><br>

<p>Here's what you can look forward to:</p><br>

<p>Day 1:
<ul>
<li>Soldier Rocket Jumping Tournament
</ul></p><br>
<p>Day 2:
<ul>
<li>Demoman Sticky Jumping
<li>Beggar's Bazooka Jumping
<li>6v9 Sixes vs. Jumpers Showmatch
</ul></p><br>

<p>And that's not all! On Day 2, you'll also have the opportunity to influence the players' outcomes by donating!</p><br>

<p>Join the Jump Fortress <a href="https://discord.gg/jumpfortress" target="_blank">Discord channel</a> for more information or their <a href="https://twitch.tv/jumpfortress" target="_blank">Twitch channel</a> to watch the event!</p><br>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=294850</link>
      <pubDate>Sat, 21 Nov 2026 21:15:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=294850</guid>
    </item>
    <item>
      <title>LBTF2 ULTITRIO Season 1</title>
      <description><![CDATA[<a href="https://fbtf.tf/leagues/21" target="_blank"><img src="https://shared.fastly.steamstatic.com/store_item_assets/steam/news/294357/015173ac8ce440166c837b80b90e392993ad6725.png?t=1795033222"></a>
(Image Credit: <a href="https://steamcommunity.com/profiles/76561199439940801" target="_blank">Goiaba</a>, <a href="https://steamcommunity.com/id/gutobak/" target="_blank">GUTOBAK</a>, and <a href="https://steamcommunity.com/profiles/76561198071145942" target="_blank">MrLego</a>)<br><br>

<p>Mercenaries, get ready for LBTF2's ULTITRIO Season 1 to be LIVE ON LEGÃƒOTV, the home of South American Team Fortress 2!</p><br>

<p>The <b>Brazilian League of Team Fortress 2</b> (Liga Brasileira de Team Fortress 2 - LBTF) is bringing more action to the South American battlefield! This time, they're bringing you <b>the very first season of ULTITRIO in South America</b>. ULTITRIO is a new competitive format currently being explored by the South American community and features a carefully assembled team of <b>1 Scout, 1 Soldier, and 1 Medic</b>.</p><br>

<p>The finest players South America has to offer will clash once again in pursuit of dominance over the next two weekends!</p><br>

<p>And who's going to bring all this action straight to your screens? <b><a href="https://www.twitch.tv/legaotv" target="_blank">LegÃ£oTV</a></b>, of course!</p><br>

<p><b>Watch all the matches LIVE on <a href="https://www.twitch.tv/legaotv" target="_blank">LegÃ£oTV</a></b>, and join the <a href="https://discord.gg/FqUfGYK6XT" target="_blank">LegÃ£oTV Discord server</a> to stay updated on match start times and announcements about upcoming events! LegÃ£oTV isn't the same without you!</p><br>

<p>Important Links:<ul>
<li><a href="https://www.twitch.tv/legaotv" target="_blank">LegaoTV</a>
<li><a href="https://discord.gg/FqUfGYK6XT" target="_blank">LegaoTV Discord</a>
<li><a href="https://fbtf.tf/leagues/21" target="_blank">FBTF Season Homepage</a>
</ul>
</p><br>]]></description>
      <link>https://www.teamfortress.com/post.php?id=294357</link>
      <pubDate>Wed, 18 Nov 2026 21:16:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=294357</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Updated cp_wildcat_event to fix missing model for Spies disguised as pumpkins
<li>Updated/Added some tournament medals
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=289665</link>
      <pubDate>Fri, 30 Oct 2026 23:18:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=289665</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Fixed smoke effect regression for Le Sapeur
<li>Updated the Chief Executor, Vested Investor's Vest, and Standing Offer to fix clipping issues
<li>Updated cp_wildcat_event<ul>
<li>Added +1 minute to the round timer
<li>Fixed a bug that allowed pumpkin-disguised players to cap at 15x speed
<li>Fixed pumpkin-disguised players not displaying as Ãœbercharged if they have a Voodoo-Cursed Soul cosmetic equipped
<li>Fixed buildings being able to be built inside the shutter door in the connector between A and B
<li>Fixed some jack-o-lanterns around the map not rendering during the waiting for players period
<li>Fixed equipped Powerup Canteens rendering while pumpkin-disguised</ul>
<li>Updated zi_atoll, zi_blazehattan, zi_devastation_final1, zi_murky, zi_sanitarium, and zi_woods<ul>
<li>Lowered edicts across the board
<li>Zombie Sniper's Spit now deals critical hits to airborne targets 
<li>Fixed Zombie Engineer building status being visible upon initial infection
<li>Fixed Reveal outline persisting on players into the next round</ul>
<li>Updated zi_atoll (additional changes)<ul>
<li>Fixed a visual bug where water would disappear in certain parts of the map
<li>Added more cover in front of the shack
<li>Enabled every BLU spawn point no matter where RED players are located</ul>
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=289185</link>
      <pubDate>Thu, 29 Oct 2026 20:29:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=289185</guid>
    </item>
    <item>
      <title>Operation: Europa</title>
      <description><![CDATA[<a href="https://europa.tf2maps.net/" target="_blank"><img src="https://steamcdn-a.akamaihd.net/steam/news/288891/europa_small.png?t=1516190994"></a>
(Image Credit: Entropy Tempus, Arma and LazerSofa)<br><br>

<p>Legend speaks of a forgotten place that holds untold riches, somewhere across the pond, where we need to establish control... Now it's time to visit this "Old World", again...</p><br>

<p><b>Welcome to Europe!</b></p><br>

<p>Operation: Europa is a <b>map-focused community project</b> that aims to bring <b>European environments</b> to TF2! There are so many places to go and see! We can't reasonably cover them all on our own, so the Operation: Europa Team calls on you, the community, to make your European maps for the project and help bring an authentic European experience to TF2!</p><br>

<p>Additionally, they are collaborating with <b>TF2Maps.net</b> to bring you a <b>Major Mapping Contest</b> centered around Europe! If you think you have what it takes, read up on the contest thread below to familiarize yourself with the rules.</p><br>

<p>It's not just maps, though! While maps are important for navigation, especially in a place like Europe, what's even more important? Style of course! A place as rich as Europe provides many opportunities for unique garments to dress yourself with so you blend right in! The project is also looking for <b>cosmetics, war paints, Unusual effects,</b> and anything else that can be submitted to the Workshop!</p><br>

<p>Important Links:<ul>
<li><a href="https://europa.tf2maps.net/" target="_blank">Official Website</a>
<li><a href="https://discord.gg/PaGunEHbGp" target="_blank">Discord Server</a>
<li><a href="https://tf2maps.net/threads/major-contest-19-operation-europa.56748/" target="_blank">TF2Maps.net Contest Thread</a>
</ul>
</p><br>]]></description>
      <link>https://www.teamfortress.com/post.php?id=288891</link>
      <pubDate>Thu, 29 Oct 2026 16:55:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=288891</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Fixed some maps not tracking play time correctly
<li>Fixed alpha channel for the updated Cozy Camper backpack image
<li>Updated cp_holyhell<ul>
<li>Fixed BLU side skybox not rendering for users with HDR enabled
<li>Improved RED side art pass
<li>Improved middle point art pass
<li>Spells get enabled and respawn permanently on the side of the team that loses middle. This can go both ways.
<li>Lowered round timer to 5 minutes
<li>After 5 minutes of any team capturing middle, instead of a stalemate, every spell gets turned into a rare variant and respawn extremely quickly. After a point gets captured in the stalemate state, the spells return back to normal.
<li>Lowered respawn wave times
<li>Gargoyles now only spawn near middle
<li>Better optimization</ul>
<li>Updated Updated zi_atoll, zi_blazehattan, zi_devastation_final1, zi_murky, zi_sanitarium, and zi_woods<ul>
<li>Fixed player models being invisible in dx8
<li>Fixed tiling HUD icon for Heal ability
<li>Fixed bad number display in the "Auto-spawn" text in the spawn picker
<li>Updated Zombie Engineer's Beacon<ul>
<li>Instead of instantly breaking, beacons inside of tight spaces will now place themselves in the closest valid location
<li>Fixed thrown toolboxes appearing offcenter
<li>Thrown toolboxes now break upon touching all clip brushes if they can't find a nearby valid location</ul>
<li>Zombie Sniper Spit cooldown changed from 9 seconds to 6 seconds
<li>Updated Zombie Pyro<ul>
<li>Increased Zombie Pyro's melee damage from 45 to 65
<li>Sticky Spew now applies a 20% movement slow 
<li>Standing on puddles of sticky spew applies an additional 20% movement slow
<li>Sticky spew puddles are now larger
<li>Spewed Demoman shield movement slow changed from -60% to -70%
<li>Humans covered in sticky spew are now tinted purple instead of black
<li>Zombie Pyro's death explosion now deals 50 damage, applies afterburn, and turns themself and victims to ash</ul>
<li>Fixed Zombie Heavy exploding into rock gibs when not holding a rock
<li>Fixed the Homewrecker not being able to destroy EMP grenades
<li>Updated Zombie Demoman charge kill icon
<li>Changed Zombie melee impact sounds into fists instead of the sloppy wet Unarmed Combat
<li>Fixed Zombie Spy dealing more damage than intended
<li>Fixed queue events with some zombie abilities
<li>Fixed Zombies sometimes moving slowly after casting an ability</ul>
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=286827</link>
      <pubDate>Fri, 16 Oct 2026 19:38:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=286827</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Added 'No Grenades' style for the General's Greatcoat
<li>Fixed regression in the Sandwich Diner war paint
<li>Fixed an exploit where the Dragon's Fury could crash the server
<li>Updated the in-game item importer to support the Medic's backpack bodygroup
<li>Updated the style names for The Damage Dealer
<li>Updated the Flor de Muerto Unusual effect to fix to fix clutter issues
<li>Updated the Electric Impulse Unusual effect to fix visibility issues
<li>Updated the Hat of Undeniable Wealth and Respect to fix missing BLU skin and low-res materials
<li>Updated koth_sawmill_event<ul>
<li>Added new portals that spawn for the team that loses the point in their own respawn room in an attempt to help them (suggestion by Dewill)
<li>Fixed RED teleport spawn being unusable by clients
<li>Fixed random particles not working on cap
<li>Fixed eyes under point not moving around
<li>Fixed clipping on roof near RED spawn
<li>Fixed damage numbers for kill zone in underworld
<li>Changed some overlays
<li>Minor Luxel optimization</ul>
<li>Updated koth_trainsawlaser<ul>
<li>Improved overall map performance
<li>Slightly lowered respawn times
<li>Added missing nobuilds to rooftops (thanks Mr. Happy Face!)
<li>Added nobuilds under stairs on each side of the map
<li>Updated some particle effects
<li>Marked some less important particles as weather effects, which allows them to be turned off for improved performance
<li>Fixed being able to shoot through balcony railings (thanks Casapillar!)
<li>Fixed stuck-in-floor bug on train that falls just outside of spawn
<li>Fixed floating light outside of map (thanks orizyre!)
<li>Fixed vphysics spam in console</ul>
<li>Updated Updated zi_atoll, zi_blazehattan, zi_devastation_final1, zi_murky, zi_sanitarium, and zi_woods<ul>
<li>Fixed Zombie ability icons sometimes turning into a white line between level changes 
<li>Fixed "Heal" ability icon creating a gray line on the screen</ul>
<li>Updated zi_murky (additional changes)<ul>
<li>Removed nobuilds from rooftops 
<li>Fixed missing human spawn triggers</ul>
<li>Updated zi_blazehattan, zi_devastation_final1, zi_sanitarium, and zi_woods (additional changes)<ul>
<li>More clipping and trigger fixes</ul>
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=285796</link>
      <pubDate>Mon, 12 Oct 2026 18:34:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=285796</guid>
    </item>
    <item>
      <title>Operation Mooncrash War Paint Contest Results</title>
      <description><![CDATA[<a href="https://steamcommunity.com/sharedfiles/filedetails/?id=3781205042" target="_blank"><img src="https://steamcdn-a.akamaihd.net/steam/news/285788/mooncrash_image_small.png?t=1516190994"></a>
(Image credit: <a href="https://steamcommunity.com/id/ryebreadmac/" target="_blank">Mac</a>)<br><br>

<p><b>The Operation Mooncrash War Paint Contest results are in!</b> After being rated based on the three criteria of Theme Adherence/Concept, Execution, and Personal Preference, the grand winners and runner-ups have been decided!</p><br>

<p>The winners and other awesome submissions have been put into the main <a href="https://steamcommunity.com/sharedfiles/filedetails/?id=3781205042" target="_blank">Operation Mooncrash Collection</a>. Every entry for the war paint contest has been placed into the <a href="https://steamcommunity.com/sharedfiles/filedetails/?id=3798614326" target="_blank">Entries Collection</a>. The project is still accepting submissions, even war paints, if you still want to contribute.</p><br>

<p>Also, the <b>Map Assets Contest deadline has been extended to the <u>end of November</b></u> and has received a prize pool boost to <u><b>330 keys</b></u>! You can still participate by making posters, world textures, gameplay assets, environment assets, and detail props.</p><br>

<p>To participate in the Map Assets Contest, join their <a href="https://discord.com/invite/6C4858e4JB" target="_blank">Discord Server</a>!</p><br>]]></description>
      <link>https://www.teamfortress.com/post.php?id=285788</link>
      <pubDate>Wed, 07 Oct 2026 21:15:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=285788</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Added sv_wallbug convar to allow previous movement behavior on community servers (related to the missed note at the bottom)
<li>Fixed view jitter that occurs and persists when playing for extended periods of time
<li>Fixed snd_mix_async from crashing the game
<li>Fixed sv_parallel_sendsnapshot
<li>Fixed Marshlands contract not activating
<li>Fixed the Skeleton Crew not hiding the Sniper bullets
<li>Fixed the Bone Chiller not hiding the correct bodygroup
<li>Fixed additional bodygroup settings for styles not being applied to disguised Spies
<li>Updated the Bounty Hunter's Brim to fix a problem with the materials
<li>Updated the Clowning Cowl<ul>
<li>Fixed minor clipping issue on Pyro's right shoulder strap for the Untucked style in some standing poses
<li>Fixed texture warping on the Tucked style</ul>
<li>Fixed the "Get a train, saw, or laser kill" objective on TrainSawLaser not counting kills
<li>Updated Marshlands to use mp_winlimit 2 like last year
<li>Updated the numbers required to complete the Scaredy-Cat bonus objectives
<li>Updated quest objectives for Outburst (VSH)
<li>Updated zi_blazehattan, zi_devastation_final1, zi_murky, zi_sanitarium, and zi_woods to fix out-of-bounds exploits using Zombie Engineer's Beacon
<li>Custom Maps<ul>
<li>Increased various limits for new custom maps
<li>Added -notjuncsdetail option to VBSP</ul>
</ul>
Missed from the Halloween update:
<ul>
<li>Fixed a bug where players could have a chance to get stuck in certain oblique angles of walls and props
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=285564</link>
      <pubDate>Mon, 05 Oct 2026 22:58:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=285564</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<ul>
<li>Adding missing zi_ strings
<li>Fixed some missing VO lines for the Taunt: One-Eyed Punt!
<li>Fixed Scout Crazy Legs using the incorrect lightwarp (community fix from Chickenman456)
<li>Updated the Skeleton Crew to add a second style that was originally missed
<li>Updated the Autumn Breeze Unusual effect to fix visibility problems
<li>Updated cp_wildcat_event<ul>
<li>Fixed an exploit where Heavy and Sniper could move full-speed while aiming
<li>Fixed Jack-o'-Potion appear/break sounds playing globally
<li>Fixed being able to capture points if using the Pain Train as a pumpkin (Community Fix by Skull)
<li>Replaced the "Collect a Halloween Pumpkin" contract objective with "Kill with a pumpkin bomb"</ul>
<li>Updated ctf_medi_evil<ul>
<li>Increased timer to 10 minutes (previously 8 minutes)
<li>Removed overtime
<li>Replaced "Kill with a pumpkin bomb" contract objective with "Get 5 kills in a single life"</ul>
</ul>]]></description>
      <link>https://www.teamfortress.com/post.php?id=285419</link>
      <pubDate>Fri, 02 Oct 2026 22:20:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=285419</guid>
    </item>
    <item>
      <title>Team Fortress 2 Update Released</title>
      <description><![CDATA[An update to Team Fortress 2 has been released. The update will be applied automatically when you restart Team Fortress 2. The major changes include:<br/>
<br/>
<b>Scream Fortress XVIII has arrived!</b>
<ul>
<li>Featuring 5 new community maps: HolyHell, Scarypass, Trainsawlaser, Medi-Evil, and Scaredy-Cat
<li>Added the Haunted Hoard Case<ul>
<li>Contains 23 new community-created cosmetic items that make up the Haunted Hoard Collection
<li>Has a chance to give a taunt Unusualifier as a bonus item</ul>
<li>Added 5 new community-contributed taunts to the Mann Co. Store<ul>
<li>Taunt: Hippocratic Hypocrite
<li>Taunt: Showrunner's Spirit
<li>Taunt: Barrel Roll
<li>Taunt: One-Eyed Punt!
<li>Taunt: Sear You Later</ul>
<li>Added 21 new community-created Unusual effects<ul>
<li>11 new effects for Unusual hats
<li>10 new effects for Unusual taunts</ul>
<li>All players who launch the game will receive a Soul Gargoyle if they don't already have one<ul>
<li>Grants access to Merasmissions and Halloween item transmutations
<li>Tracks Merasmissions completed and souls collected</ul>
<li>All Halloween Contracts have been reset, allowing them to be completed again
<li>Added new Contracts for this year's featured community maps
<li>Completing a Halloween Contract will give players a classic Halloween item and the chance for a Haunted Hoard Case
<li>Continue last year's event by collecting the souls of dead players for your Soul Gargoyle by killing enemies, doing map objectives, or collecting the Soul Gargoyles that spawn in the maps
<li>All cosmetic and taunt Cases will grant Halloween 2026 Unusual effects instead of their normal Unusual effects during the event. This does not include Crates.
<li>Join Halloween matches by using the Special Events category in Casual
<li>Scream Fortress XVIII runs through November 7th, 2026
</ul>
<b>General</b>
<ul>
<li>Fixed ÃœberCharge response rules not playing for Halloween items (community fix from robbilookatme)
<li>Fixed missing lighting parameters for the Scottish Resistance materials (community fix from Lindon)
<li>Fixed client crash related to missing HUDAutoAim element (community fix from flower)
<li>Fixed TFBot crash related to moving control points (community fix from BetaM)
<li>Fixed joining a new lobby while being revived locking up the camera (community fix from Vlad)
<li>Fixed misplaced muzzle attachment for The AWPer Hand (community fix from dilbertron2)
<li>Fixed the Pomson's kill icon bleeding into the Wrap Assassin's (community fix from Grampa Swood)
<li>Fixed Spy disguising as a player without primary weapon (community fix from leemustache)
<li>Fixed invalid Soul Gargoyle locations on Helltower (community fix from Kimmy)
<li>Fixed bad computer_wall02b material (community fix from DiskIntegrity)
<li>Added convars to control ready countdown (community fix from nemmy)
<li>Fixed a bug where HUD item meters weren't always being cleared/loaded properly
<li>Fixed cosmetics attached to ragdolls not cloaking with the ragdolls when killed with a weapon like Your Eternal Reward
<li>Fixed crit boost material effect not working on several weapons
<li>Added OnDropTeam1 and OnDropTeam2 outputs for item_teamflag
<li>Fixed Summer 2024 Cosmetic Key and Summer 2024 Cosmetic Key backpack images
<li>Updated style strings for the Chief Executor, Vested Investor's Vest, and Standing Offer
<li>Updated The Hundekopf to fix a problem with the paint mask
<li>Updated the Chief Executor<ul>
<li>Added style names 
<li>Fixed style preview window orientation 
<li>Added missing hat bodygroup to the third style 
<li>Added style names for the Standing Offer and Vested Investors Vest</ul>
<li>Updated the Handsome Ranger<ul>
<li>Updated UVs to prevent mipmapping with the paint region
<li>Increased the size of the cigarette in the "Off Duty" style</ul>
<li>Updated the Long Shot<ul>
<li>Updated the textures to reduce the strength of the normal map & ambient occlusion
<li>Updated the backpack icon to reflect these change</ul>
<li>Updated the Night Riders<ul>
<li>Updated the textures to reduce the strength of the normal map & ambient occlusion
<li>Updated the backpack icon to reflect these change</ul>
<li>Updated The Lo-Fi Longwave logo to add a second style with the updated logo
<li>Updated/Added some tournament medals
<li>Updated the Standing Offer<ul>
<li>Fixed clipping issues
<li>Fixed a wrongly assigned UV
<li>Fixed paint texture issues</ul>
<li>Updated the Vested Investor's Vest to fix some clippling issues
<li>Updated Le Morne Uniforme to fix some LOD issues
<li>Updated backpack images for Le Sapeur and Le Morne Uniforme
<li>Updated Beaten and Bruised<ul>
<li>Optimized model exports, reducing file size
<li>Fixed location and rotation of the Style and Paint preview
<li>Improved head bandage geometry
<li>Reduced clipping with other cosmetics
<li>Reduced normal map compression artifacts on Pyro and Engineer's cracked lenses
<li>Updated textures, improving blue team texture variation
<li>Fixed Nightmare style selfillum not displaying as intended
<li>Updated backpack image</ul>
<li>Updated Hard Hearing<ul>
<li>Optimized model exports, reducing file size
<li>Fixed location and rotation of the Style and Paint preview
<li>Reduced clipping with other cosmetics
<li>Fixed a gap above the brim on some classes
<li>Updated textures to better match class colors
<li>Adjusted phong values slightly
<li>Sniper now takes off his hat when melee taunting on the "Hearing Issue" style</ul>
<li>Updated koth_sawmill_event to fix missing materials in the underworld
<li>Updated ctf_2fort to fix inconsistent DX level setting for the grain_elevator01 prop (community fix from sonomahyenaz)
<li>Updated cp_dustbowl to fix func_occluder problem in stage 3 (community fix from sonomahyenaz)
<li>Updated cp_well to fix Engineers building in RED's forward spawn room (community fix from sonomahyenaz)
<li>Updated pl_redwood<ul>
<li>Fixed visual stuttering on players using a zipline
<li>Fixed bug that would break client collision with certain entities  
<li>Fixed zipline sounds being interrupted when the user fires their weapon
<li>Fixed some cases where ziplines would not take players in the desired direction
<li>Fixed the The Mantreads and The Thermal Thruster not dealing damage when landing on players after dismounting a zipline
<li>Dismounting a zipline while wielding The Winger now boosts jump height by 25%
<li>Reduced speed gained from dismounting a zipline shortly after shield charging
<li>Adjusted zipline dismount input to help prevent accidental early dismounts</ul>
<li>Updated pd_mannsylvania<ul>
<li>Reduced duration of the Vampire Buff from 20 > 15 seconds
<li>Added a 5 second speed boost for players exiting Dracula's Castle
<li>Added additional player voice lines that can play upon exiting Dracula's Castle
<li>Removed some particle effects from the capture zone in Dracula's Castle for visual clarity
<li>Map now precaches audio on map load, this fixes a major stutter issue when entering Dracula's Castle for the first time (Thanks Aar!)
<li>Fixed players not being forced into melee in the ending sequence
<li>Fixed some issues with sound scripts calling sounds that don't exist
<li>Updated the texture on the resupply cabinets to help them stand out from the environment more
<li>Reduced the amount of edicts taken up by converting some dynamic objects into static ones
<li>Increased number of active pumpkin bombs on the map
<li>Lighting adjustments
<li>Minor visual tweaks
<li>Optimizations</ul>
<li>Updated koth_demolition<ul>
<li>Replaced the health and ammo pack platforms with new ones made by Goobert
<li>Updated the control point to have a neutral version matching RED and BLU (thanks Goobert)
<li>Replaced the textures under the water to save file size
<li>Replaced the team logos and oil rig overlays with new ones
<li>Extended the space between the playable area and the invisible wall on the sea
<li>Removed a bit of brushwork on the crane to avoid players bonking against it when using the jump pad
<li>Moved the jump pad back a bit and gave it more strength
<li>Removed the last bits of func_nobuild on the crane platform
<li>Added two broken catwalks on the side of the crane platform
<li>Added a new broken catwalk behind both spawns alongside cover and a trimp spot
<li>Added a new shortcut on the radio towers connecting to the previously mentioned catwalk to give players another way out of spawn (Thanks ItJazzy for the suggestion)
<li>Added a set of catwalks hanging from the point platform under the point to add a new flank route for players (Thanks ItJazzy for the suggestion) 
<li>Added a small health pack in the furnace rooms of each team
<li>Added decorative lights under the point
<li>Upgraded the health pack on the furnace room from medium to full
<li>Upgraded the health pack on the office building from small to medium
<li>Removed some ropes under the point
<li>Fixed some pipes fading too soon
<li>Fixed some weird collision near the spawns that messed with blast jumps
<li>Administrator now reacts when a player dies to the Evil Deer. Try at your own risk.</ul>
<li>Updated zi_atoll, zi_blazehattan, zi_devastation_final1, zi_murky, zi_sanitarium, and zi_woods<ul>
<li>General Changes<ul>
<li>Players can no longer be selected as a starting Zombie two rounds in a row
<li>Dying during setup now respawns you instantly
<li>Players who are dead or spectating when the round begins now considered infected
<li>The B.A.S.E Jumper can now be deployed at any point in the round
<li>Jumper weapons no longer have decreased max ammo</ul>
<li>Zombie Changes<ul>
<li>New Feature: Zombie Spawn Picker<ul>
<li>On respawn, Zombies will be able to manually choose which spawn point to spawn at<ul>
<li>Pressing your left and right mouse inputs will cycle through all spawn points
<li>Pressing your jump input will spawn you at your current spawn point</ul>
<li>If no inputs are pressed, you will automatically respawn after a short time</ul>
<li>Zombies are no longer ÃœberCharged when respawning
<li>Zombies can change class while picking a spawn point</ul>
<li>Zombies now drop a small ammo pack
<li>Zombies now receive Mini-Crits when the Zombie team is below the starting infection quota
<li>Updated Zombie viewmodel animations and removed view punch when attacking
<li>Updated Zombie playermodels and third person animations (thanks Coolchao Zhao!)
<li>Updated Zombie ability icons with polished art (thanks TheLazerSofa!)
<li>Respawning Zombies no longer play lightning visuals and thunder sounds
<li>Zombies no longer leave a trail of green footsteps, no longer emit green fog, and can now ragdoll
<li>Updated Zombie Engineer<ul>
<li>Zombie Engineer has a new "Beacon" ability<ul>
<li>Throw a toolbox to erect a beacon that Zombies can respawn at
<li>Beacons are the default spawn point for Zombies in the new Spawn Picker feature
<li>Beacons can be destroyed by Survivors
<li>Each Zombie Engineer can only have one beacon active at a time</ul></ul>
<li>Updated Zombie Spy<ul>
<li>Zombie Spy has been given Zombie Engineer's old "EMP Grenade"<ul>
<li>Like before, the EMP grenade will temporarily disable buildings around it after detonation
<li>EMP Grenade blast highlights Survivors and buildings like the previous "Reveal" ability
<li>No longer instantly detonates when directly hitting a building
<li>Now takes half as long to detonate
<li>Reveal and EMP duration changed from 6.5s to 5.5s
<li>Reveal range changed from 1000HU to 900HU
<li>EMP range changed from 500HU to 450HU</ul>
<li>Max Health lowered to 125
<li>Melee damage changed from 100% to 69%</ul>
<li>Updated Zombie Pyro<ul>
<li>Zombie Pyro has a new "Sticky Spew" ability<ul>
<li>Spew balls of tar at Survivors, coating them in disorienting liquid that hinders their movement-based weapons</ul>
<li>No longer drops a medium health kit on death
<li>Fire resistance changed from 100% to 70%
<li>No longer ignites players on hit or deals bonus damage to burning Survivors</ul>
<li>Updated Zombie Heavy<ul>
<li>Zombie Heavy has a new "Rock Hurl" ability<ul>
<li>Grab a chunk of concrete from the ground, lift it, and heave it at Survivors
<li>Survivors in the radius of the concrete get knocked back and take damage
<li>Survivors directly hit by the concrete get stunned and take additional damage
<li>Buildings hit by concrete are temporarily disabled</ul>
<li>Added loud footsteps
<li>Knockback resistance changed from 100% to 85%
<li>Damage vs buildings changed from 120 to 90
<li>No longer drops a medium health kit on death</ul>
<li>Updated Zombie Sniper<ul>
<li>Spit can now settle on slopes, staircases, and rooftops</ul>
<li>Updated Zombie Demoman<ul>
<li>Explosive Charge's channel period has full aim control</ul>
<li>Updated Zombie Soldier<ul>
<li>Pouncing Zombie Soldiers now play a whistling falling sound</ul>
<li>Bug Fixes<ul>
<li>Fixed Zombies sometimes being immune to headshots
<li>Fixed a bug where Zombie Sniper's Spit would not create a puddle on impact with a building
<li>Fixed Zombie Heavy's attack damaging through Bonk! Atomic Punch and ÃœberCharge
<li>Fixed Zombie Medic leaving dispensers behind when changing class, spectating or disconnecting
<li>Fixed Survivors sometimes starting with no ammo or metal
<li>Fixed "game_text" entities leaking when a player disconnects or changes class mid-respawn
<li>Fixed the starting Zombie quota being able to select a spectator or a dead survivor</ul></ul>
<li>Updated zi_atoll (additional changes)<ul>
<li>Removed a zombie spawn beneath the cliff shack
<li>Returned full ammo pack in the turbine room
<li>Removed Uber effect from spawning zombies</ul>
<li>Updated zi_blazehattan (additional changes)<ul>
<li>Reworked lighting and updated the visuals across the map
<li>Reworked zombie spawns to create safer zones for Survivors
<li>Reworked the grinder building and the evacuation center
<li>Removed fence in cargo crate pile to allow for more rotations
<li>Added more pickups across the map
<li>Cleaned up collisions
<li>Fixed Survivor respawn wave time being too long
<li>Reduced round timer from 210s to 180s
<li>Removed little nobuild zones from on top of various crates and barrels
<li>Optimization pass</ul>
<li>Updated zi_devastation_final1 (additional changes)<ul>
<li>Added Zombie access to the surface above the parking garage, allowing them to drop down onto higher floors
<li>Simplified and clarified Zombie spawns
<li>Added Survivor access to third floor vents corridor
<li>Removed nobuild triggers from third floor cars
<li>Brightened dark corners
<li>Lowered the water in the parking lot bottom floor</ul>
<li>Updated zi_murky (additional changes)<ul>
<li>The previously condemned Mudpuppy clearance tunnels are now opened
<li>Mudpuppy spawn points have been removed and moved to the docks
<li>Reduced some pickup spawns
<li>Decreased fog and lightened ambient lighting for improved visibility
<li>Lowered volume of soundscape effects
<li>Cleaned, fixed, added, and decluttered collisions around the map
<li>Merged props to improve performance
<li>Updated water visuals and removed expensive reflection effects
<li>Adjusted pumpkin bomb spawns</ul>
<li>Updated zi_sanitarium (additional changes)<ul>
<li>Removed outside ladder access to the roof. You'll have to take the stairs.
<li>Removed Uber effect from spawning zombies
<li>Removed access to sloped roof adjacent to the sanitarium rooftop
<li>Removed a wooden barrier near the upstairs bathroom
<li>Removed some wooden plank walkways connecting several balconies
<li>Fixed being able to attack through window frames
<li>Fixed bad clipping and stuck spots around wooden scaffolding
<li>Shortened Far Z clip plane for optimization
<li>Added "Ding" noise when the elevator arrives at its location</ul>
<li>Updated zi_woods (additional changes)<ul>
<li>Updated Zombie spawn zones
<li>Reworked the boathouse roof
<li>Terraformed cliffs around the lake
<li>Added access to raised terrain platforms
<li>Added health and ammo platform in the wooded pathway to the docks
<li>Added clipping to tall rock spires
<li>Brightened some dark spots of the forest
<li>Made the airboat easier to jump over and into
<li>Increased round timer from 120s to 160s
<li>Optimization pass</ul>
</ul>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=285134</link>
      <pubDate>Thu, 01 Oct 2026 19:04:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=285134</guid>
    </item>
    <item>
      <title>Art Pass Contest</title>
      <description><![CDATA[<a href="https://discord.gg/y9b4QeFWv" target="_blank"><img src="https://steamcdn-a.akamaihd.net/steam/news/283924/artpass26_small.png?t=1516190994"></a>
(Image credit: Concept - <a href="https://steamcommunity.com/profiles/76561198914938199/" target="_blank">Endi</a>, SFM - <a href="https://steamcommunity.com/id/old_mann_forgot_his_age/" target="_blank">Oldmann</a>)<br><br>

<p><b>Movin' out!</b></p><br>

<p>The Hammer.tf (not an actual URL) community is proud to announce their first <b>ART-PASS CONTEST!</b> Participants will art-pass an existing KOTH map donated by a community member! As for the theme, there is no theme! Jungle? City? Swamp? Halloween? Uncle Jerry's house? Participants have total creative control, so go wild with any and all ideas!</p><br>

<p>And there will be prizes! The prize pool of <b>60+ Keys</b> will be split amongst 3 winners!</p><br>

<p>In order to qualify, all submissions must be made in their <a href="https://discord.gg/y9b4QeFWv" target="_blank">Discord server</a>, where the VMF and BSP files for the map can also be found. Submissions must be made before the deadline, <b>November 26th</b>, in order to be considered eligible for the contest.</p><br>

<p>Join their <a href="https://discord.gg/y9b4QeFWv" target="_blank">Discord server</a> for more details, the rules, and to participate! Happy mapping!</p><br>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=283924</link>
      <pubDate>Mon, 21 Sep 2026 19:57:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=283924</guid>
    </item>
    <item>
      <title>Operation Lithium Lunacy</title>
      <description><![CDATA[<a href="https://abyss.tf/" target="_blank"><img src="https://steamcdn-a.akamaihd.net/steam/news/283588/lithium26_small.png?t=1506190994"></a>
(Image credit: <a href="https://steamcommunity.com/profiles/76561199697369210/" target="_blank">Phlogster</a>)<br><br>

<p>Mercenaries, the hot wind blows... the snow is melting... the air becomes polluted... and we detect the very presence of Gray Mann's Armageddon, but his robots aren't playing around anymore. They've taken on a gruesome approach that only the most talented warriors can handle. How rude of them to disrupt the aftermath of America's Independence Day... only now have they decided to really get serious. Did Gray Mann even plan any of those attacks? Has he been failing miserably until now? No matter the answer, reload your weapons, prepare your explosives, fill up your canteens, and stock up on upgrades because this war is where Gray Mann is the most red-blooded he's ever been, it will be the final war if you don't plan accordingly...</p><br>

<p>Operation Lithium Lunacy is a brand new Mann vs. Machine charity event brought to you by Abyss MvM featuring 9 intermediate, 9 advanced, 2 nightmare, and 10 bone-breakingly hard expert missions across 28 maps. Complete at least 6 missions to earn in-game medals! Event servers are available worldwide in North America, Europe, Asia, and Australia. <a href="https://abyss.tf/" target="_blank">Click here to get started</a>!</p><br>

<p>Is that all of the missions? Have you thought Gray Mann's limit test in the fall of 2023 was too easy and short lived? Think again, because now you can play a total of 3 master difficulty missions. This is crazy, right?! After 3 years, Abyss MvM has secretly worked with Gray Mann to create 3 new super hard missions designed for the fearless, challenge-seeking warriors among you. Alongside them is a returning master mission from the fall of 2023, redesigned to fit what we'll call the "new skill level" of our willing  contestants.</p><br>

<p>Whether you have witnessed the 3 impossible challenges or not, you can also donate to <a href="https://tiltify.com/ocean-connections" target="_blank">Ocean Connections</a> and help the lives of seals. Three in-game medals are available for donating! Have the link to your Steam profile ready and <a href="https://tiltify.com/@abyssmvm/operation-lithium-lunacy" target="_blank">click here for more information</a>.</p><br>

<p>Good luck to you brave mercenaries on battling Gray Mann's toughest war, and best of all this event has no deadline!</p><br>

<p>Important Links:<ul>
<li><a href="https://abyss.tf/" target="_blank">Event website</a>
<li><a href="https://steamcommunity.com/groups/abyssmvm" target="_blank">Steam group</a>
<li><a href="https://discord.gg/DjZBbW62MP" target="_blank">Discord server</a>
</ul>
</p><br>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=283588</link>
      <pubDate>Fri, 18 Sep 2026 18:01:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=283588</guid>
    </item>
    <item>
      <title>MGE.tf is back!</title>
      <description><![CDATA[<a href="https://mge.tf/" target="_blank"><img src="https://steamcdn-a.akamaihd.net/steam/news/282069/mge_sept26_small.png?t=1506190994"></a>
(Image credit: Poster Design - <a href="https://steamcommunity.com/profiles/76561198281644091/" target="_blank">Sennie</a>, SFM - <a href="https://steamcommunity.com/id/athenacutie/" target="_blank">Athena</a>)<br><br>

<p><b><a href="https://mge.tf/" target="_blank">MGE.tf</a> is back for another season</b>! This time, they're returning bigger than ever with <b>2 new game modes and 2 new regions</b>! Whether you're here to prove yourself or have fun with your friends, there are now more ways than ever to get involved. And there's more than bragging rights on the line. <b>Medals and keys</b> will be up for grabs for the best players and teams!</p><br>

<p><ul><li><b>MGE 1v1, MGE 2v2, Ultiduo, and BBALL</b> will all be available this season!
<li>Competition will take place across <b>North America, Europe, Asia, Australia, and South America</b>!
<li><b>BBALL and Ultiduo will be FREE to enter</b>!
<li>Players will compete for <b>Keys, medals, and glory</b>!
<li>Players will compete in a <b>6-week regular season</b> followed by playoffs!
<li>Sign-ups will be open until <b>October 3rd</b>!</p><br></ul>

<b><u>MGE 1v1 & 2v2</u></b>
<p>Ready to find out how good you actually are? MGE 1v1 and 2v2 are back for another season! Whether you're fighting solo or with a teammate, every round is a chance to outplay your opponent. Sharpen your mechanics, earn glory, and climb to the top! Grab a teammate you won't end up blaming and sign up now!</p><br>

<b><u>Ultiduo</u></b>
<p>Think you and your duo make the perfect pair? Ultiduo is back! Grab a Medic (or a Soldier) and work together to outplay the other duo. Keep your partner alive, land your shots, and come out on top. This season, Ultiduo will be completely free to enter! Grab your favorite teammate and sign up now!</p><br>

<b><u>BBALL</u></b>
<p>BBALL is back! Grab a teammate and hit the court! It's time to put your teamwork to the test and show off your moves and aim. Whether you're a seasoned BBALL player or just looking to give it a shot, there's no better time to step onto the court and compete. And just like Ultiduo, BBALL is completely free to enter this season! So lace up your boots, get ready to ball, and try not to get dunked on!</p><br>

<p>With more ways to compete, more regions to climb, new prizes to chase, and more players to fight, the next season of <a href="https://mge.tf/" target="_blank">MGE.tf</a> is shaping up to be their biggest yet! There are more opportunities than ever to compete and prove yourself.</p><br>

<p>Think you have what it takes? <a href="https://mge.tf/signup" target="_blank">Register now</a>! Sign-ups close on <b>October 3rd</b>! Don't miss your chance!</p><br>

<p>Important Links:<ul>
<li><a href="https://mge.tf/signup" target="_blank">Sign-ups</a>
<li><a href="https://mge.tf/discord" target="_blank">Discord</a>
<li><a href="https://www.youtube.com/@mge.tf.1v1" target="_blank">YouTube</a>
</ul>
</p><br>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=282069</link>
      <pubDate>Wed, 09 Sep 2026 17:01:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=282069</guid>
    </item>
    <item>
      <title>Australian Hightower Highjinx 2026</title>
      <description><![CDATA[<a href="https://ozfortress.com/leagues/97" target="_blank"><img src="https://steamcdn-a.akamaihd.net/steam/news/280478/highjinx26_small.png?t=1506190994"></a><br><br>

<p>Australian Hightower Highjinx is back! After years of being dormant in the deep outback, it returns not only with its iconic Australium coated medals but the same Hightower Highjinx you know and love! Players of all skill levels are welcome to sign up <a href="https://ozfortress.com/leagues/97" target="_blank">here</a>. The format will be 9v9 and will require a minimum of 9 players in order to sign up and play!</p><br>

<p>You can also donate to help a good cause and receive shiny medals! A $5AUD donation will get you a glowing green donation badge! Donate $25AUD to receive the glowing true blue Royalty badge as well! Be fast, however, because the cup starts on September 12th!</p><br>

<p>More info can be found in the <a href="https://discord.com/invite/7E6kC2H" target="_blank">Ozfortress Discord</a>.</p><br>

<p>Don't miss out! Join in on the Highjinx!</p><br>
]]></description>
      <link>https://www.teamfortress.com/post.php?id=280478</link>
      <pubDate>Fri, 21 Aug 2026 22:00:00 +0000</pubDate>
      <guid isPermaLink="true">https://www.teamfortress.com/post.php?id=280478</guid>
    </item>
  </channel>
</rss>
"#;

#[test]
fn filters_tf2_feed_items() {
    let items = rss_reader::parse_feed_items(RSS_FIXTURE.as_bytes()).expect("valid RSS fixture");
    let updates = rss_reader::filter_feed_items::<TeamFortress2Feed>(items);

    assert_eq!(updates.len(), 17);
    assert!(
        updates
            .iter()
            .all(|update| update.item.title() == Some("Team Fortress 2 Update Released"))
    );
    assert!(
        !updates
            .iter()
            .any(|update| update.item.title() == Some("Australian Hightower Highjinx 2026"))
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

    unrelated_embed.title = Some("Australian Hightower Highjinx 2026".to_owned());
    unrelated_embed.url = Some("https://www.teamfortress.com/post.php?id=280478".to_owned());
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
