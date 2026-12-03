<div align=center>
    <img src="./assets/logo.png" width="200" alt="disaity logo" />

<h3>Disaity</h3>

<p>
    A batteries-included Rust framework for Discord bots, on top of
    <a href="https://github.com/serenity-rs/serenity" target="_blank">serenity</a> and
    <a href="https://github.com/serenity-rs/poise" target="_blank">poise</a>,
    with built-in commands.
</p>

</div>

<div align="center">

[![CI](https://github.com/AhmedEhab-SG/disaity/actions/workflows/ci.yml/badge.svg)](https://github.com/AhmedEhab-SG/disaity/actions/workflows/ci.yml)
[![Status](https://img.shields.io/badge/status-experimental-7c1f1f?logo=labex&logoColor=white)](<>)
[![crates.io](https://img.shields.io/crates/v/disaity?style=flat-square&color=D4AF37&logo=rust)](https://crates.io/crates/disaity)
[![docs.rs](https://img.shields.io/docsrs/disaity?style=flat-square&logo=docsdotrs)](https://docs.rs/disaity)
[![Guide](https://img.shields.io/badge/guide-mdBook-blue?style=flat-square&logo=mdbook)](https://github.com/AhmedEhab-SG/disaity/blob/main/guide/src/SUMMARY.md)
[![Rust Version](https://img.shields.io/badge/rust-latest-orange?logo=rust&logoColor=orange)](https://www.rust-lang.org)

</div>

<br/>

> [!NOTE]
> Disaity is experimental. It works, but the API will still change.

## Documentation

Look at [Guide](https://github.com/AhmedEhab-SG/disaity/blob/main/guide/src/SUMMARY.md). It goes throw all the framework features.

To understand the code structure, read [Architecture](https://github.com/AhmedEhab-SG/disaity/blob/main/ARCHITECTURE.md).

## Quick startup

You need Rust, a C compiler and CMake see [Installation](https://github.com/AhmedEhab-SG/disaity/blob/main/guide/src/installation.md).

Add it from git (until it releases on crate.io):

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

`cargo run`, then type `!ping` in your server. [Your First Bot](https://github.com/AhmedEhab-SG/disaity/blob/main/guide/src/first-bot.md) takes it from there to a music bot.

## Examples

```sh
git clone https://github.com/AhmedEhab-SG/disaity
cd disaity
cp .env.example .env        # then fill in CLIENT_TOKEN

cargo run --example basic
```

For more see [examples](https://github.com/AhmedEhab-SG/disaity/blob/main/crates/disaity/examples)

Some examples like `default` play music, so it needs some bins you can run `-- -bi` to download them. See [Binaries](https://github.com/AhmedEhab-SG/disaity/blob/main/guide/src/cli/binaries.md).

## Built-in

**Music.** Can play YouTube and SoundCloud playlists by plain text or links.

**Personas.** The bot's behaves with specific character can be configured or created.

**Chat.** Register an AI to talk to your choosen character and take actions or manage on servers built-in commands or your created.

**Server management.** Commands to manage server and it's memebers.

**Subscriptions.** A group of persistent handlers with subcommands to run a events.

## Features and Imporvments

See [Roadmap](./ROADMAP.md)

## Contributing

See [Contributing](./CONTRIBUTING.md).
