# Contributing

Thanks for helping improve Update Bot. The maintained application is in
[`update_bot/`](./update_bot/); run development commands from that directory.

## Development setup

Install Rust with support for the 2024 edition. To run the bot locally, copy
[`update_bot/.env.example`](./update_bot/.env.example) to `.env` in the
`update_bot/` directory and set your own `BOT_TOKEN` and `UPDATE_CHANNEL_ID`.
Never commit `.env` or share a real bot token.

Tests use local fixtures and do not need a bot token or a live Fluxer server.
From the repository root:

```sh
cd update_bot
cargo fmt --all -- --check
cargo test
```

## Adding a game feed

Each feed has a small implementation and focused fixture-based tests:

1. Add a module under [`update_bot/src/games/`](./update_bot/src/games/).
   Implement `FeedSpec` with the feed URL and a rule that matches only the
   intended update items. Implement `GameFeed` with the display metadata and
   embed-history matching rule; override formatting or image hooks only when
   the feed needs special handling.
2. Declare the module in
   [`update_bot/src/games/mod.rs`](./update_bot/src/games/mod.rs).
3. Add its configuration key and display name to
   [`update_bot/src/game_config.rs`](./update_bot/src/game_config.rs).
4. Register the feed and its configuration key in
   [`update_bot/src/main.rs`](./update_bot/src/main.rs).
5. Add representative fixture tests under
   [`update_bot/tests/games/`](./update_bot/tests/games/) and register the
   source and test modules in
   [`update_bot/tests/games.rs`](./update_bot/tests/games.rs). Cover item
   filtering, embed contents, and any feed-specific formatting or image
   behavior.

Prefer realistic, minimal fixtures and avoid relying on live feed requests in
tests. Keep feed selection, matching, and formatting changes covered by focused
tests.

## Pull requests

- Keep changes focused and describe the user-visible behavior being changed.
- Run formatting and the full test suite before opening a pull request.
- Include or update tests for behavior changes, and update documentation when
  setup or configuration changes.
- Do not include credentials, private server details, or generated build
  artifacts.
