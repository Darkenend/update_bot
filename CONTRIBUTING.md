# Contributing

Thanks for helping improve Update Bot. The application source, tests, and
Cargo package are in the repository root.

In this development, we strictly adhere to [Gitflow](https://www.atlassian.com/git/tutorials/comparing-workflows/gitflow-workflow) to ensure a standard way of work and make sure stuff gets orderly pushed.

## Branches

### main

The current release version of the code, containing production-ready releases.

### develop

The integration branch for active development and completed feature work.

### feature

Branches for new functionality, created from `develop` and merged back into `develop`.

### release

Branches that prepare an upcoming release, created from `develop` and merged into `main` and `develop`.

### hotfix

Branches that fix production issues, created from `main` and merged into `main` and `develop`.

### support

Branches that maintain older released versions for long-term support.

### Version tag

We don't use any version tags, it's simply [semantic versioning](https://semver.org/).

## Development setup

Install Rust with support for the 2024 edition. To run the bot locally, copy
[`.env.example`](./.env.example) to `.env` from the repository root and set
your own `BOT_TOKEN` and `UPDATE_CHANNEL_ID`. Never commit `.env` or share a
real bot token.

Tests use local fixtures and do not need a bot token or a live Fluxer server.
Run these checks from the repository root:

```sh
cargo fmt --all -- --check
cargo test
```

## Adding a game feed

Each feed has a small implementation and focused fixture-based tests:

1. Add a module under [`src/games/`](./src/games/).
   Implement `FeedSpec` with the feed URL and a rule that matches only the
   intended update items. Implement `GameFeed` with the display metadata and
   embed-history matching rule; override formatting or image hooks only when
   the feed needs special handling.
2. Declare the module in [`src/games/mod.rs`](./src/games/mod.rs).
3. Add its configuration key and display name to
   [`src/game_config.rs`](./src/game_config.rs).
4. Register the feed and its configuration key in [`src/main.rs`](./src/main.rs).
5. Add representative fixture tests under [`tests/games/`](./tests/games/) and
   register the source and test modules in [`tests/games.rs`](./tests/games.rs).
   Cover item filtering, embed contents, and any feed-specific formatting or
   image behavior.

Prefer realistic, minimal fixtures and avoid relying on live feed requests in
tests. Keep feed selection, matching, and formatting changes covered by focused
tests.

## AI usage disclosure

If AI tools contributed materially to a change, disclose that assistance in
the pull request description. Briefly identify the tools used and the parts of
the change they helped create or review. Contributors remain responsible for
checking AI-generated code and documentation for correctness, security,
license compliance, and suitability for the project.

## Pull requests

- Keep changes focused and describe the user-visible behavior being changed.
- Run formatting and the full test suite before opening a pull request.
- Include or update tests for behavior changes, and update documentation when
  setup or configuration changes.
- Do not include credentials, private server details, or generated build
  artifacts.
