# Your First Bot

This page gets a bot answering with `!ping`, then we turn it into a music bot.

## 1. Make the bot on Discord

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) and create an application.
2. In **Bot**, press **Reset Token** and copy the token.
3. Still in **Bot**, turn on **Server Members Intent** and **Message Content Intent**. Disaity asks for both, and Discord refuses the connection if they're off.
4. In **OAuth2**, open the URL generator, tick `bot` and `applications.commands`, pick the permissions your bot needs, and open the link to add the bot to your server.

## 2. Add the token

After [Installation](installation.md), create a `.env`. Add `.env` to `.gitignore`:

```sh
CLIENT_TOKEN=paste-your-token-here
```

## 3. Write the bot

In `src/main.rs`:

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_command(CommandId::Ping).run().await
}
```

- `crate = "disaity::tokio"` tokio is re-exported pass crate (this will change see [roadmap](https://github.com/AhmedEhab-SG/disaity/tree/main/ROADMAP.md)).
- `Client::new()` starts with prefix `!` and default persona.
- `with_command(CommandId::Ping)` adds one built-in command.
- `run()` connects, and keeps the bot running until the program stops.

```sh
cargo run
```

Once the bot is online, type `!ping` or `/ping` in your server and it answers `Pong!`.

## 4. Make it play music

Swap the one command for every music command, plus `help`, `join`, `leave` and `ping`:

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

`play` needs ffmpeg and yt-dlp. If you don't have them installed, disaity can download them into a `bin/` folder. With `cargo run` that folder goes in your project's root. To put it somewhere else, set `DISAITY_HOME`, see [Binaries](cli/binaries.md#the-home-folder).

Download them once, then run the bot:

```sh
cargo run -- -bi
cargo run
```

`-bi` is alias for `bin install`, and `--` passes it through cargo to your bot. Add `/bin` to `.gitignore`.

yt-dlp also needs [Node.js](https://nodejs.org) for YouTube.

Join a voice channel and type `!play lofi hip hop`.

## Next

[Environment](environment.md) lists every setting `.env` can hold. [The Client](core/client.md) covers everything else you can give the client.
