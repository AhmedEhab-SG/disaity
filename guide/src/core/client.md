# The Client

`Client` is the bot builder. You configure it's capabilities, then call `run()`.

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_tracing()
        .with_commands(Commands::new().with_category(Category::Music))
        .with_command(CommandId::Help)
        .with_handlers(Handlers::all())
        .run()
        .await
}
```

## What you can configure

| Method                                            | What it adds                                                                               |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `with_command(id)`                                | one built-in command, see [Built-in Commands](../commands/built-in.md)                     |
| `with_commands(Commands)`                         | built-in commands, picked by id or by category                                             |
| `with_raw_commands([...])`                        | your own poise commands, as you wrote them, see [Your Own Commands](../commands/custom.md) |
| `with_handler(h)`, `with_handlers(...)`           | event handlers, see [Handlers](handlers.md)                                                |
| `with_subscription(s)`, `with_subscriptions(...)` | subscriptions, see [Built-in Subscriptions](../subscriptions/built-in.md)                            |
| `with_feature(f)`, `with_features(...)`           | anything that implements `Feature`, see [Features](features.md)                            |
| `with_data(data)`                                 | your own persona, prefix, keys or shared state, see [Data and Config](data.md)             |
| `with_intents(intents)`                           | adds gateway intents to the default set, see [Intents](#intents)                           |
| `without_intents(intents)`                        | takes gateway intents out of the default set                                               |
| `with_tracing()`                                  | turns logs on, see [Environment](../environment.md)                                        |

## What `run()` does

1. Initialize the CLI. See [The disaity Command](../cli/commands.md).
2. Collects the commands and handlers you pass.
3. Sets up only what those commands need: it finds ffmpeg and yt-dlp, connects to the AI, and opens the database. If a key or a program is missing, it stops here with an error.
4. Connects to Discord. Once the bot is ready, it registers the slash commands and runs every handler's setup.

After that, `run()` only returns if the connection fails for good.

## Intents

Default intents are:

```rust
fn default_intents() -> GatewayIntents {
    GatewayIntents::non_privileged()
        | GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_VOICE_STATES
        | GatewayIntents::GUILD_INTEGRATIONS
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::DIRECT_MESSAGES
}
```

That covers every built-in command and handler. To change it, add or take out what you need:

```rust
use disaity::{prelude::*, serenity::all::GatewayIntents};

// a bot that also wants presences
let client = Client::new().with_intents(GatewayIntents::GUILD_PRESENCES);

// a slash-only bot, with no privileged intents to turn on
let client = Client::new()
    .without_intents(GatewayIntents::MESSAGE_CONTENT | GatewayIntents::GUILD_MEMBERS);
```

Taking intents out can break things without an error, so be careful while removing.
