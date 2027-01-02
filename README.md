# Update Bot

A Rust bot for Fluxer that monitors game announcement RSS feeds and posts new
updates to a configured channel. It checks enabled feeds on startup, monitors
them hourly, and avoids reposting updates already present in the channel.

Currently it does feature a web interface or anything as the idea is that this bot is hosted for each server, with allowing to have your settings running on your end. Self-hosting is the way.

## Features

- Monitors selected game RSS feeds and formats announcements as embeds.
- Posts new updates to a Fluxer channel, or logs them when no channel is
  configured.
- Supports `!updates` to check enabled feeds on demand and `!ping` as a
  connectivity check.
- Supports an all-feed setting or a case-insensitive, comma-separated subset.

## Supported feeds

| `ENABLED_GAMES` key | Game |
| --- | --- |
| `marathon` | Marathon |
| `deadlock` | Deadlock |
| `teamfortress2` | Team Fortress 2 |
| `gfl2_haoplay` | Girls' Frontline 2: Exilium (Haoplay) |
| `poe2` | Path of Exile 2 |

## Requirements

- Rust with support for the 2024 edition.
- A Fluxer application and its token.
  - User Settings → Applications → Create Application
- A Fluxer channel ID for posting updates.

Give the bot access to the update channel, including permission to view the
channel, read message history, send messages, and embed links.

## Setup

From the repository root, create a local environment file from the example:

```sh
cp .env.example .env
```

Edit `.env` with your bot token and channel ID:

```dotenv
BOT_TOKEN=your_bot_token
UPDATE_CHANNEL_ID=your_channel_id
ENABLED_GAMES=marathon,deadlock,teamfortress2,gfl2_haoplay,poe2
RUST_LOG=info
```

Configuration:

| Variable | Required | Description |
| --- | --- | --- |
| `BOT_TOKEN` | Yes | Fluxer bot token. |
| `UPDATE_CHANNEL_ID` | No | Channel for update posts. If unset, updates are logged but not posted. |
| `ENABLED_GAMES` | No | Comma-separated feed keys from the table above. Unset or `all` enables every feed; keys are case-insensitive. |
| `RUST_LOG` | No | Logging filter; defaults to `info`. For example, use `debug` for more detail. |

Keep `.env` private; never commit a real bot token.

## Run

Run from the repository root:

```sh
cargo run
```

The bot checks feeds on startup and then hourly. In Fluxer, `!updates` starts
an immediate check of enabled feeds when issued in the configured update
channel, and `!ping` verifies that the bot can respond to messages.

## Test

Run from the repository root:

```sh
cargo test
```
