# Introduction

Disaity is a Rust framework for Discord bots that play music, talk in character and help run a server. It's built on [serenity](https://github.com/serenity-rs/serenity), [poise](https://github.com/serenity-rs/poise) and [songbird](https://github.com/serenity-rs/songbird), it has default commands able to extend.

A music bot could be like:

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

## How this book is laid out

- **Getting Started** installs disaity and gets a bot online.
- **Core** explains what everything else builds on: the client, its data, handlers, features, replies and AI. Read these in order.
- **Config**, **Commands**, **Handlers**, **Subscriptions** and **CLI** each cover one crate of the workspace. They're for looking things up.

Unless a page says otherwise, every name comes from `disaity` - `lib.rs`, and most of them are in `disaity::prelude`.

To see how disaity works inside, read [ARCHITECTURE.md](https://github.com/AhmedEhab-SG/disaity/blob/main/ARCHITECTURE.md).
