# Replying

Commands answer with three macros instead of calling `ctx` methods:

```rust
use disaity::prelude::*;

/// roll a die
#[command(crate = "disaity::poise", slash_command, prefix_command)]
async fn roll(ctx: Context<'_>) -> Result<(), Error> {
    let n = ctx.id() % 6 + 1;

    reply!(ctx, format!("you rolled a {n}"));

    Ok(())
}
```

| Macro                     | In a prefix command           | In a slash command                           |
| ------------------------- | ----------------------------- | -------------------------------------------- |
| `say!(ctx, text)`         | posts the text                | posts an embed in the persona's accent color |
| `reply!(ctx, text)`       | replies to the user's message | same as `say!`                               |
| `send!(ctx, reply, text)` | sends any `CreateReply`       | same                                         |

`say!` also takes a few options:

- `say!(ctx, text, color = 0xff0000)` picks the embed color. `reply!` takes it
  too.
- `say!(ctx, text, application_only)` only answers slash commands.
- `say!(ctx, text, prefix_only)` only answers prefix commands.

All three use `?` inside, so the function has to return `Result<_, Error>`.

## Why macros

Some [AI](../core/ai.md) commands could runs the registerd commands, the macros
don't post. They record the text, and the called command hands it to the model
as what the tool command said. Then it answers at the end.

## Errors

Return an error and the user sees its text:

```rust
let guild_id = ctx.guild_id().ok_or("This only works in servers.")?;
```

Failed checks, missing permissions and bad arguments get a short message too. In
slash commands these embeds use the persona's `error` color, and on a prefix
command the bot also reacts with ❌.

If a command panics, the user doesn't see the panic. They get a line from the
persona's `guild.on_error` instead, see [Personas](../config/personas.md#keys).

## Reactions

`ctx.utils()` has helpers for reacting to the user's message.

| Method                                         | What it does                           |
| ---------------------------------------------- | -------------------------------------- |
| `add_reactions(&['🎵'])`                       | adds the reactions                     |
| `delete_self_reactions(&['🎵'])`               | takes them back                        |
| `on_error_react(None::<&[char]>)`              | clears the bot's reactions and adds ❌ |
| `start_loading_react()`, `end_loading_react()` | 🔃 while working, then ✅              |

`ctx.utils()` comes from `ContextExt`, and the reaction methods from
`ReactionUtils`.
