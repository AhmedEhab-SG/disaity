<div align=center>
    <img src="./.github/assets/logo.png" width="200" alt="disaity logo" />

<h3>Disaity</h3>

<p>
    A batteries-included Rust framework for Discord bots, on top of
    <a href="https://github.com/serenity-rs/serenity" target="_blank">serenity</a> and
    <a href="https://github.com/serenity-rs/poise" target="_blank">poise</a>,
    with built-in commands and persona.
</p>

</div>

<div align="center">

[![CI](https://github.com/AhmedEhab-SG/disaity/actions/workflows/ci.yml/badge.svg)](https://github.com/AhmedEhab-SG/disaity/actions/workflows/ci.yml)
[![Status](https://img.shields.io/badge/status-experimental-7c1f1f?logo=labex&logoColor=white)](<>)
[![Guide](https://img.shields.io/badge/guide-mdBook-blue?style=flat-square&logo=mdbook)](https://ahmedehab-sg.github.io/disaity/)
[![Rust Version](https://img.shields.io/badge/rust-1.94%2B-orange?logo=rust&logoColor=orange)](https://www.rust-lang.org)

<!-- [![crates.io](https://img.shields.io/crates/v/disaity?style=flat-square&color=D4AF37&logo=rust)](https://crates.io/crates/disaity) -->
<!-- [![docs.rs](https://img.shields.io/docsrs/disaity?style=flat-square&logo=docsdotrs)](https://docs.rs/disaity) -->

</div>

<br/>

> [!NOTE]
>
> Disaity is experimental. It works, but the API will still change.

## Documentation

Look at [Guide](https://ahmedehab-sg.github.io/disaity/). It goes throw all the
framework features.

To understand the code structure, read [Architecture](./ARCHITECTURE.md).

## Quick startup

You need Rust, a C compiler and CMake see
[Installation](https://ahmedehab-sg.github.io/disaity/installation).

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

`cargo run`, then type `!ping` in your server.
[Your First Bot](https://ahmedehab-sg.github.io/disaity/first-bot) takes it from
there to a music bot.

## Examples

```sh
git clone https://github.com/AhmedEhab-SG/disaity
cd disaity
cp .env.example .env        # then fill in CLIENT_TOKEN

cargo run --example basic
```

For more see [examples](./examples)

Some examples like `default` play music, so it needs some bins you can run
`-- -bi` to download them. See
[Binaries](https://ahmedehab-sg.github.io/disaity/cli/binaries).

## Built-in

**Music.** Play from any provider track or playlists from plain text or links.

**Personas.** Configure or create a specific character for the bot to behave as.

**Chat.** Register an AI to talk as your chosen character, take actions, and
manage servers using the built-in commands or yours.

**Server management.** Commands to manage a server and its members.

**Subscriptions.** A group of persistent handlers with subcommands that run in
the background.

## Features and Imporvments

See [Roadmap](./ROADMAP.md)

## Contributing

See [Contributing](./CONTRIBUTING.md).
