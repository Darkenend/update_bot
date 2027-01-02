#[allow(dead_code)]
#[path = "../src/rss_reader.rs"]
mod rss_reader;

#[allow(dead_code)]
#[path = "../src/game_feed.rs"]
mod game_feed;

#[allow(dead_code)]
#[path = "../src/games/deadlock.rs"]
mod deadlock;

#[allow(dead_code)]
#[path = "../src/games/marathon.rs"]
mod marathon;

#[allow(dead_code)]
#[path = "../src/games/teamfortress2.rs"]
mod teamfortress2;

#[allow(dead_code)]
#[path = "../src/games/gfl2_haoplay.rs"]
mod gfl2_haoplay;

#[allow(dead_code)]
#[path = "../src/games/poe2.rs"]
mod poe2;

#[path = "games/deadlock.rs"]
mod deadlock_tests;

#[path = "games/marathon.rs"]
mod marathon_tests;

#[path = "games/teamfortress2.rs"]
mod teamfortress2_tests;

#[path = "games/gfl2_haoplay.rs"]
mod gfl2_haoplay_tests;

#[path = "games/poe2.rs"]
mod poe2_tests;
