# Custom Commands

Build commands using [poise](https://docs.rs/poise) command macros. poise is re-exported, so points at it with `crate = "disaity::poise"`. (this will change see [roadmap](https://github.com/AhmedEhab-SG/disaity/tree/main/ROADMAP.md))

```rust
use disaity::{prelude::*, tokio};

/// says hello back
#[command(crate = "disaity::poise", slash_command, prefix_command)]
async fn hello(ctx: Context<'_>) -> Result<(), Error> {
    reply!(ctx, format!("hello {}", ctx.author().name));
    Ok(())
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_command(CommandId::Help)
        .with_raw_commands([hello()])
        .run()
        .await
}
```

- `Context` and `Error` are wrapper around poise, so the command can reach the bot's [Data](../core/data.md).
- Reply with `say!`, `reply!` and `send!`, see [Replying](../core/replies.md).
- Give them a `category = "..."` in the macro to group them, or they default under "other".

The [with_cmds example](https://github.com/AhmedEhab-SG/disaity/blob/main/crates/disaity/examples/with_cmds.rs) has a command with subcommands.

## Checks

The checks the built-in commands use are yours too. They go in poise's `check`, and a failed one tells the user why:

```rust
use disaity::{Check, prelude::*};

/// only works next to the bot
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    guild_only,
    check = "Check::same_vc"
)]
async fn vibe(ctx: Context<'_>) -> Result<(), Error> {
    say!(ctx, "nice song");
    Ok(())
}
```

| Check                    | Passes when                                                           |
| ------------------------ | --------------------------------------------------------------------- |
| `Check::same_vc`         | you're in the bot's voice channel                                     |
| `Check::diff_vc`         | you're in a voice channel the bot isn't in                            |
| `Check::not_empty_queue` | the queue has something in it                                         |
| `Check::user_not_deafen` | you're not deafened                                                   |
| `Check::not_mute`        | the bot isn't muted                                                   |
| `Check::dm_with_auth`    | it's in a server, or it's the [owner](../config/info.md#owner) in DMs |

## Guards

Guards are safety checks before taking an action on someone. They need the member or role your command got, so you call them at the top of the body instead of putting them in `#[command]`:

```rust
use disaity::{Guard, prelude::*, serenity::all::Member};

/// times out a member
#[command(crate = "disaity::poise", slash_command, prefix_command, guild_only)]
async fn hush(ctx: Context<'_>, member: Member) -> Result<(), Error> {
    Guard::outranks(ctx, &member).await?;
    // ...
    Ok(())
}
```

| Guard                           | Passes when                                                                                                     |
| ------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `Guard::outranks(ctx, &member)` | the member isn't you, bot or server owner, and their top role is below both yours and the bot's                 |
| `Guard::role_below(ctx, &role)` | the role isn't @everyone or managed by a bot or integration, and it sits below both your top role and the bot's |

## What a command needs

If your command needs AI, a database or a binary, mark it with a [`CommandMeta`](../core/meta.md) in the macro's `custom_data`:

```rust
use disaity::{prelude::*, tokio};

/// sums up a long text
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    custom_data = CommandMeta::new().needs(Needs { ai: true, ..Default::default() })
)]
async fn tldr(ctx: Context<'_>, #[rest] text: String) -> Result<(), Error> {
    let ai = ctx.data().ai.as_ref().ok_or("AI is not set up on this bot.")?;
    // ...
    Ok(())
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_raw_commands([tldr()]).run().await
}
```

To see what each need sets up and which key it wants, [see Needs](../core/meta.md#needs). Here's the database one:

```rust
use disaity::{prelude::*, sqlx};

/// how many notes this server saved
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    guild_only,
    custom_data = CommandMeta::new().needs(Needs { db: true, ..Default::default() })
)]
async fn notes(ctx: Context<'_>) -> Result<(), Error> {
    let db = ctx.data().db.as_ref().ok_or("No database on this bot.")?;
    let guild_id = ctx.guild_id().map(|id| id.get() as i64);

    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM notes WHERE guild_id = ?")
        .bind(guild_id)
        .fetch_one(&db.pool)
        .await?;

    say!(ctx, format!("{count} notes saved"));
    Ok(())
}
```

Create your tables once, in a [handler's](../handlers/custom.md#background-work) `setup`, not in every command.

## AI run commands

[AI](chat.md) only runs commands when meta is added, see [AiAccess](../core/meta.md#aiaccess):

```rust
/// says hello back
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    custom_data = CommandMeta::new().ai_access(AiAccess::General)
)]
async fn hello(ctx: Context<'_>) -> Result<(), Error> {
    reply!(ctx, format!("hello {}", ctx.author().name));
    Ok(())
}
```

The model sees the command's name, doc comment, and its parameters with their `#[description]`.
