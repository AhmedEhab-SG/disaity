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
| `with_handler(h)`, `with_handlers(...)`           | event handlers, see [Handlers](./handlers.md)                                              |
| `with_subscription(s)`, `with_subscriptions(...)` | subscriptions, see [Built-in Subscriptions](../subscriptions/built-in.md)                  |
| `with_feature(f)`, `with_features(...)`           | anything that implements `Feature`, see [Features](./features.md)                          |
| `with_data(data)`                                 | your own persona, prefix, keys or shared state, see [Data and Config](./data.md)           |
| `with_tracing()`                                  | turns logs on, see [Environment](../environment.md)                                        |
| `intents(intents)`                                | override the default intents, this could break the bot see [Intents](#intents)             |

## What `run()` does

1. Initialize the [CLI](../cli/commands.md).
2. Collects the all commands and handlers.
3. Sets up only what those commands need: bins, AI, and database. If a key or a
   program is missing, it stops.
4. Connects to Discord. Once the bot is ready, it registers the slash commands
   and runs every handler's setup.

After that, `run()` only returns on failer.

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

> [!IMPORTANT]
>
> That covers every built-in command and handler. overrite them may make things
> not working properly.

```rust
use disaity::{prelude::*, serenity::all::GatewayIntents};

// overrite default intents
let client = Client::new().intents(
    GatewayIntents::non_privileged()
        | GatewayIntents::GUILD
        | GatewayIntents::GUILD_PRESENCES,
);
```
