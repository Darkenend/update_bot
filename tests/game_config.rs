#[path = "../src/game_config.rs"]
mod game_config;

use std::collections::HashSet;

#[test]
fn defaults_to_all_games() {
    assert_eq!(
        game_config::parse_enabled_games(None).unwrap(),
        registered_game_keys()
    );
}

#[test]
fn parses_a_case_insensitive_comma_separated_game_list() {
    assert_eq!(
        game_config::parse_enabled_games(Some(" Deadlock, GFL2_HAOPLAY,POE2,deadlock ".to_owned()))
            .unwrap(),
        HashSet::from(["deadlock", "gfl2_haoplay", "poe2"])
    );
}

#[test]
fn rejects_empty_and_unknown_game_lists() {
    assert!(game_config::parse_enabled_games(Some(" ".to_owned())).is_err());
    assert!(game_config::parse_enabled_games(Some("marathon,unknown".to_owned())).is_err());
    assert!(game_config::parse_enabled_games(Some("all,deadlock".to_owned())).is_err());
}

#[test]
fn accepts_all_as_a_convenience_value() {
    assert_eq!(
        game_config::parse_enabled_games(Some("ALL".to_owned())).unwrap(),
        registered_game_keys()
    );
}

#[test]
fn catalog_contains_the_haoplay_feed_name() {
    let haoplay = game_config::GAME_CATALOG
        .iter()
        .find(|game| game.key == "gfl2_haoplay")
        .expect("Haoplay is a configured game feed");

    assert_eq!(
        haoplay.display_name,
        "Girls' Frontline 2: Exilium (Haoplay)"
    );
}

fn registered_game_keys() -> HashSet<&'static str> {
    game_config::GAME_CATALOG
        .iter()
        .map(|game| game.key)
        .collect()
}
