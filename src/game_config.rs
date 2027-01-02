//! Parses environment configuration for selecting which game feeds to check.

use std::collections::HashSet;

/// Configuration key and display name for a feed registered with the bot.
pub(crate) struct GameDefinition {
    /// Value accepted in `ENABLED_GAMES`.
    pub(crate) key: &'static str,
    /// Human-readable name used in startup logs.
    pub(crate) display_name: &'static str,
}

/// The catalog of feeds supported by configuration and startup logging.
pub(crate) const GAME_CATALOG: &[GameDefinition] = &[
    GameDefinition {
        key: "marathon",
        display_name: "Marathon",
    },
    GameDefinition {
        key: "deadlock",
        display_name: "Deadlock",
    },
    GameDefinition {
        key: "teamfortress2",
        display_name: "Team Fortress 2",
    },
    GameDefinition {
        key: "gfl2_haoplay",
        display_name: "Girls' Frontline 2: Exilium (Haoplay)",
    },
    GameDefinition {
        key: "poe2",
        display_name: "Path of Exile 2",
    },
];

/// Parses `ENABLED_GAMES` into the set of feed keys to monitor.
///
/// Accepted keys are listed in [`GAME_CATALOG`]; matching is case-insensitive
/// and duplicate keys are ignored. An unset value or `all` enables every
/// catalogued feed.
///
/// # Errors
///
/// Returns an error if the value is empty, contains an unknown key, or combines
/// `all` with another value.
pub(crate) fn parse_enabled_games(value: Option<String>) -> Result<HashSet<&'static str>, String> {
    let all_games = || GAME_CATALOG.iter().map(|game| game.key).collect();
    let Some(value) = value else {
        return Ok(all_games());
    };
    if value.trim().is_empty() {
        return Err("ENABLED_GAMES must list one or more games.".to_owned());
    }

    let mut enabled = HashSet::new();
    for game in value.split(',').map(str::trim).map(str::to_ascii_lowercase) {
        if game == "all" {
            if enabled.is_empty() && value.trim().eq_ignore_ascii_case("all") {
                return Ok(all_games());
            }
            return Err(
                "Use ENABLED_GAMES=all by itself, or provide a comma-separated game list."
                    .to_owned(),
            );
        }
        let Some(game_key) = GAME_CATALOG
            .iter()
            .find(|definition| definition.key == game)
            .map(|definition| definition.key)
        else {
            let valid_games = GAME_CATALOG
                .iter()
                .map(|definition| definition.key)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!(
                "Unknown game '{game}' in ENABLED_GAMES. Valid games: {valid_games}."
            ));
        };
        enabled.insert(game_key);
    }
    Ok(enabled)
}
