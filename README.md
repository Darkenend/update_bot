# Update Bot

A Rust bot for Fluxer that monitors game announcement RSS feeds and posts new
updates to a configured channel. It checks for new updates when it starts and
then hourly, and avoids reposting updates already present in the channel.

The maintained application and its tests are in [`update_bot/`](./update_bot/).

## Features

- Monitors selected game RSS feeds and formats announcements as embeds.
- Posts new updates to a Fluxer channel, or logs them when no channel is
  configured.
- Supports `!updates` to check enabled feeds on demand and `!ping` as a
  connectivity check.
- Lets you enable all feeds or choose a comma-separated subset.

## Supported feeds

| `ENABLED_GAMES` key | Game |
| --- | --- |
| `marathon` | Marathon |
| `deadlock` | Deadlock |
| `teamfortress2` | Team Fortress 2 |
| `gfl2_haoplay` | Girls' Frontline 2: Exilium (Haoplay) |

## Requirements

- Rust with support for the 2024 edition.
- A Fluxer bot account and its token.
- A Fluxer channel ID for posting updates.

Give the bot access to the update channel, including permission to view the
channel, read message history, send messages, and embed links.

## Setup

From the repository root, enter the application directory and create a local
environment file from the example:

```sh
cd update_bot
cp .env.example .env
```

Edit `.env` with your bot token and channel ID:

```dotenv
BOT_TOKEN=your_bot_token
UPDATE_CHANNEL_ID=your_channel_id
ENABLED_GAMES=marathon,deadlock,teamfortress2,gfl2_haoplay
RUST_LOG=info
```

Configuration:

| Variable | Required | Description |
| --- | --- | --- |
| `BOT_TOKEN` | Yes | Fluxer bot token. |
| `UPDATE_CHANNEL_ID` | No | Channel for update posts. If unset, updates are logged but not posted. |
| `ENABLED_GAMES` | No | Comma-separated feed keys from the table above. Unset or `all` enables every feed. |
| `RUST_LOG` | No | Logging filter; defaults to `info`. For example, use `debug` for more detail. |

Keep `.env` private; never commit a real bot token.

## Run

Run these commands from the `update_bot/` directory:

```sh
cargo run
```

The bot checks feeds on startup and then hourly. In Fluxer, `!updates` starts
an immediate check of enabled feeds, and `!ping` verifies that the bot can
respond to messages.

## Test

From the `update_bot/` directory:

```sh
cargo test
```
