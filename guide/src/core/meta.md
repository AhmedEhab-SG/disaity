# Command Meta

`CommandMeta` is the way to pass into disaity to a features or configuration for
a command on `custom_data` [poise](https://docs.rs/poise) argument.

```rust
use disaity::prelude::*;

/// sums up a long text
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    custom_data = CommandMeta::new()
        .needs(Needs { ai: true, ..Default::default() })
        .ai_access(AiAccess::General)
)]
async fn tldr(ctx: Context<'_>, #[rest] text: String) -> Result<(), Error> {
    let ai = ctx.data().ai.as_ref().ok_or("AI is not set up on this bot.")?;
    // ...
    Ok(())
}
```

Built-in commands get theirs from the [command registry](../config/registry.md).
Custom commands needs to be set.

## What it holds

| Method                | Default           | What it's for                                   |
| --------------------- | ----------------- | ----------------------------------------------- |
| `needs(Needs)`        | nothing           | what the client sets up before the bot connects |
| `ai_access(AiAccess)` | `AiAccess::Never` | whether assist may run the command              |
| `with(value)`         | none              | any data of your own, one value per type        |

## Needs

When the bot starts. If a key or a program is missing, it won't connect.

| Field              | Sets up             | Require                                                                | You reach it with           |
| ------------------ | ------------------- | ---------------------------------------------------------------------- | --------------------------- |
| `ai: true`         | the AI connection   | [`AI_URL`](ai.md)                                                      | `ctx.data().ai`             |
| `db: true`         | the SQLite database | [`DB_PATH`](../environment.md)                                         | `ctx.data().db`             |
| `bin: Vec<Bin::*>` | finds target bin    | a copy in `bin/` or on your `PATH`, see [Binaries](../cli/binaries.md) | `Binaries::target*?.path()` |

## AiAccess

| Value               | Means                                                        |
| ------------------- | ------------------------------------------------------------ |
| `AiAccess::Never`   | AI never sees the command. The default                       |
| `AiAccess::General` | AI may run it, for users who have its `required_permissions` |

## Custom data

`with()` keeps type `Any` on the command, one per type, and `get` reads it back:

```rust
use disaity::prelude::*;

struct Limit(u32);

/// shows the limit
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    custom_data = CommandMeta::new().with(Limit(5))
)]
async fn limit(ctx: Context<'_>) -> Result<(), Error> {
    let limit = CommandMeta::of(ctx.command()).and_then(|meta| meta.get::<Limit>());

    if let Some(Limit(n)) = limit {
        say!(ctx, format!("the limit is {n}"));
    }

    Ok(())
}
```
