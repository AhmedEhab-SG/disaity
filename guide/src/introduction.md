# Introduction

Disaity is a batteries-included Rust framework for Discord bots, on top of
[serenity](https://github.com/serenity-rs/serenity) and
[poise](https://github.com/serenity-rs/poise), with built-in commands and
persona.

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

The `music` category has `play`, `queue`, `skip` and the rest of its commands,
with `other` category `help`, `join`, `leave` and `ping`. They work as `!play`
and as `/play`, and the bot talks with the default persona.

## What you need

- Rust, a C compiler and CMake. See [Installation](./installation.md).
- A Discord bot token.
- For music, needs external binaries and Node.js. [CLI](./cli/binaries.md) can
  download the bins.
- For chat, an AI model, could be local or cloud. To setup see
  [.env](./environment.md).

## How this guide is laid out

- **Getting Started** installs disaity and gets a bot online.
- **Core** explains what everything else builds on: the client, its data,
  handlers, features, replies and AI. Read these in order.
- **Other Sections** cover each crate of the workspace. They're for looking
  things up.

To find out about the code layout, read
[ARCHITECTURE.md](https://github.com/AhmedEhab-SG/disaity/blob/main/ARCHITECTURE.md).
