<div align=center>
    <img src="./assets/logo.png" width="200" alt="disaity logo" />

<h3>Disaity</h3>

<p>
    A Rust framework for building Discord music and chat bots, on top of
    <a href="https://github.com/serenity-rs/serenity" target="_blank">serenity</a>,
    <a href="https://github.com/serenity-rs/poise" target="_blank">poise</a> and
    <a href="https://github.com/serenity-rs/songbird" target="_blank">songbird</a>.
</p>

</div>

<div align="center">

[![CI](https://github.com/AhmedEhab-SG/disaity/actions/workflows/ci.yml/badge.svg)](https://github.com/AhmedEhab-SG/disaity/actions/workflows/ci.yml)
[![Status](https://img.shields.io/badge/status-experimental-7c1f1f?logo=labex&logoColor=white)](<>)
[![crates.io](https://img.shields.io/crates/v/disaity?style=flat-square&color=D4AF37&logo=rust)](https://crates.io/crates/disaity)
[![docs.rs](https://img.shields.io/docsrs/disaity?style=flat-square&logo=docsdotrs)](https://docs.rs/disaity)
[![Rust Version](https://img.shields.io/badge/rust-latest-orange?logo=rust&logoColor=orange)](https://www.rust-lang.org)

</div>

<br/>

Disaity gives you a Discord bot that plays music, talks in character with any AI model, helps run your server, and posts free game giveaways. You pick the parts you want, and write your own commands next to them as plain poise commands.

> [!NOTE]
> Disaity is experimental. It works, but the API will still change.

## Documentation

The guide is in [docs/](https://github.com/AhmedEhab-SG/disaity/blob/main/docs/src/SUMMARY.md). It starts with a bot that answers `!ping` and goes through the client, personas, every built-in command, AI, subscriptions and the `disaity` command.

To see how it works inside, read [ARCHITECTURE.md](https://github.com/AhmedEhab-SG/disaity/blob/main/ARCHITECTURE.md).

## Getting started

You need Rust, a C compiler and CMake, and Node.js for music. [Installation](https://github.com/AhmedEhab-SG/disaity/blob/main/docs/src/installation.md) has the commands for each OS.

Disaity isn't on crates.io yet, because it waits on the next poise release. Add it from git:

```sh
cargo new my-bot && cd my-bot
cargo add disaity --git https://github.com/AhmedEhab-SG/disaity
```

Put your bot token in a `.env` file next to `Cargo.toml`:

```sh
CLIENT_TOKEN=your-token
```

And replace `src/main.rs`:

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_command(CommandId::Ping).run().await
}
```

`cargo run`, then type `!ping` in your server. [Your First Bot](https://github.com/AhmedEhab-SG/disaity/blob/main/docs/src/first-bot.md) takes it from there to a music bot.

## Examples

```sh
git clone https://github.com/AhmedEhab-SG/disaity
cd disaity
cp .env.example .env        # then fill in CLIENT_TOKEN

cargo run --example basic
```

| Example                                                   | What it shows                                                        |
| --------------------------------------------------------- | -------------------------------------------------------------------- |
| [basic](crates/disaity/examples/basic.rs)                 | the smallest bot, with one command                                   |
| [with_cmds](crates/disaity/examples/with_cmds.rs)         | your own command, with subcommands                                   |
| [default](crates/disaity/examples/default.rs)             | everything built in, so it needs every key in `.env`                 |
| [multi_persona](crates/disaity/examples/multi_persona.rs) | two bots in one program, each with its own token, prefix and persona |

`default` and `multi_persona` play music, so run them once with `-- -bi` to download ffmpeg and yt-dlp. See [Binaries](https://github.com/AhmedEhab-SG/disaity/blob/main/docs/src/cli/binaries.md).

## What's in it

**Music.** YouTube and SoundCloud links, playlists, Spotify links matched on YouTube, or plain search text. It plays through yt-dlp, which disaity can download for you.

**Personas.** The bot's name, voice, replies and statuses live in a TOML file. Emilia and Rem come built in, and you can override any part of them.

**Chat.** `ask` talks to any AI model as the persona. `assist` reads a casual request and runs the bot's own commands for it, and asks you first before anything like a kick.

**Server management.** Kick, move members between voice channels, give and take roles, with Discord's role rules checked first.

**Subscriptions.** Background feeds a server signs up for. Free games from every store is built in, saved in SQLite.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
