# Data and Config

Every command and handler can reach the bot's `Data`. It holds the config, an HTTP client, the AI and database connections when needed, and a shared state you can add.

| Field    | What it is                                                       |
| -------- | ---------------------------------------------------------------- |
| `config` | the persona, the bot info, the command registry and the env keys |
| `http`   | a `reqwest::Client`, shared by everything that fetches           |
| `ai`     | the [AI](ai.md) connection, `None` unless a command needs it     |
| `db`     | the SQLite database, `None` unless a command needs it            |

In a command it's `ctx.data()`. In a handler it's `cx.data`.

## The defaults

Without `with_data`, the client builds one for you, the same as:

```rust
let data = DataBuilder::new().build().await?;
```

That's the default persona, the `!` prefix, the built-in command registry, and the keys read from the environment.

## Changing the config

`ConfigBuilder` takes the parts you want to change. Whatever you leave out keeps its default.

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    let data = DataBuilder::new()
        .with_config(
            ConfigBuilder::new()
                .with_persona(Persona::new(Preset::Rem))
                .with_info(Info::new().with_prefix("?"))
                .build(),
        )
        .build()
        .await?;

    Client::new()
        .with_command(CommandId::Help)
        .with_data(data)
        .run()
        .await
}
```

| Method                   | See                                       |
| ------------------------ | ----------------------------------------- |
| `with_persona`           | [Personas](../config/personas.md)         |
| `with_info`              | [Bot Info](../config/info.md)             |
| `with_env`               | [Environment](../environment.md)          |
| `with_commands_registry` | [Command Registry](../config/registry.md) |

`DataBuilder::with_http` swaps in your own HTTP client, if you want different timeouts or a proxy.

## Your shared state

`with_state` stores one value of any type, and `state::<T>()` gets it back:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

use disaity::{prelude::*, tokio};

struct Stats {
    calls: AtomicU64,
}

/// how many times this was called
#[command(crate = "disaity::poise", slash_command, prefix_command)]
async fn stats(ctx: Context<'_>) -> Result<(), Error> {
    let stats = ctx.data().state::<Stats>()?;
    let calls = stats.calls.fetch_add(1, Ordering::Relaxed) + 1;

    say!(ctx, format!("called {calls} times"));

    Ok(())
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    let data = DataBuilder::new()
        .with_state(Stats { calls: AtomicU64::new(0) })
        .build()
        .await?;

    Client::new()
        .with_raw_commands([stats()])
        .with_data(data)
        .run()
        .await
}
```

There's one slot, so use `with_state` once or it will be overwrite.

You only ever get a `&T`, so anything that changes needs smart pointer like `Atomic`, `Mutex` or `RwLock`.
