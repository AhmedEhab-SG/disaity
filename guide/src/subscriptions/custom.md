# Custom Subscription

A struct of persistent handlers with subcommands to run a events that implements
[`SubscriptionModule`](../core/features.md#subscriptions).

```rust
use std::sync::Arc;

use disaity::{poise::Command, prelude::*, serenity::all::ChannelId, tokio};

/// post news in a channel
#[command(crate = "disaity::poise", slash_command, prefix_command, required_permissions = "MANAGE_GUILD")]
async fn set(ctx: Context<'_>, channel: ChannelId) -> Result<(), Error> {
    // save this server and `channel` in ctx.data().db
    say!(ctx, format!("posting news in <#{channel}>"));
    Ok(())
}

/// stop posting news
#[command(crate = "disaity::poise", slash_command, prefix_command, required_permissions = "MANAGE_GUILD")]
async fn clear(ctx: Context<'_>) -> Result<(), Error> {
    // remove this server from ctx.data().db
    say!(ctx, "stopped posting news");
    Ok(())
}

/// where news goes
#[command(crate = "disaity::poise", slash_command, prefix_command)]
async fn status(ctx: Context<'_>) -> Result<(), Error> {
    // read this server's channel from ctx.data().db
    Ok(())
}

struct NewsPoster;

#[async_trait]
impl Handler for NewsPoster {
    async fn setup(&self, ctx: &HandlerCtx<'_>) -> Result<(), Error> {
        // create the table in ctx.data.db, then spawn the loop that polls and posts
        Ok(())
    }
}

struct News;

impl SubscriptionModule for News {
    fn name(&self) -> &'static str {
        "news"
    }
    fn set(&self) -> Command<Data, Error> {
        set()
    }
    fn clear(&self) -> Command<Data, Error> {
        clear()
    }
    fn status(&self) -> Command<Data, Error> {
        status()
    }
    fn handlers(&self) -> Vec<Arc<dyn Handler>> {
        vec![Arc::new(NewsPoster)]
    }
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_subscription(News).run().await
}
```

Commands will be `/news set`, `/news clear` and `/news status`.

- `set`, `clear` and `status` are normal poise commands, so write them like
  [custom commands](../commands/custom.md).
- The handler does the work, usually in `setup`. See
  [background work](../handlers/custom.md#background-work).

## What it needs

It's persistent, so by default it needs database `ctx.data().db`. see
[`DB_PATH`](../environment.md) to setup it.

You can override `needs` if needs other utils like `ai` or `bin` as a
[command's needs](../core/meta.md#needs):

```rust
fn needs(&self) -> Needs {
    Needs::default() // no db by default
}
```
