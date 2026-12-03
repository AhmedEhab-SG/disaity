# Introduction

Disaity is a batteries-included Rust framework for Discord bots, on top of [serenity](https://github.com/serenity-rs/serenity) and [poise](https://github.com/serenity-rs/poise), with built-in commands.

For example, a bot with the built-in music commands:

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_commands(Commands::new().with_categories([Category::Music, Category::Other]))
        .run()
        .await
}
```

The `music` category has `play`, `queue`, `skip` and the rest of its commands, with `other` category `help`, `join`, `leave` and `ping`. They work as `!play` and as `/play`, and the bot talks with the default persona.

## What you need

- Rust, a C compiler and CMake. See [Installation](installation.md).
- A Discord bot token.
- For music, ffmpeg, yt-dlp and Node.js. Cli can download the binaries needed.
- For chat, an AI model. A local one through Ollama works, and so do the hosted ones.

## How this guide is laid out

- **Getting Started** installs disaity and gets a bot online.
- **Core** explains what everything else builds on: the client, its data, handlers, features, replies and AI. Read these in order.
- **Config**, **Commands**, **Handlers**, **Subscriptions** and **CLI** each cover one crate of the workspace. They're for looking things up.

Unless a page says otherwise, every name comes from `disaity` - `lib.rs`, and most of them are in `disaity::prelude`.

To find where things are in the code, read [ARCHITECTURE.md](https://github.com/AhmedEhab-SG/disaity/blob/main/ARCHITECTURE.md).
