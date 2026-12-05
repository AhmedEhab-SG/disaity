# Data and Config

`Data` are passed every command and handler. It holds the config, an HTTP client, the AI and database when needed and states.

| Field    | What it is                                             |
| -------- | ------------------------------------------------------ |
| `config` | persona, info, registery, env and all configs needed   |
| `http`   | a `reqwest::Client`, shared by everything that fetches |
| `ai`     | the [AI](./ai.md) connection, Optional                 |
| `db`     | the SQLite database, Optional                          |

In a command it's `ctx.data()`. In a handler it's `ctx.data`.

## The defaults

Without `with_data`, the client builds one for you, the same as:

```rust
let data = DataBuilder::new().build().await?;
```

Data defaults to persona, `!` prefix, built-in command registry, and env keys.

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

`with_state` stores one value of type any:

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

Multiple `with_state` gets overwrite. (will change in the future, see [roadmap](https://github.com/AhmedEhab-SG/disaity/blob/main/ROADMAP.md))
