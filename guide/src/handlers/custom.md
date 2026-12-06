# Custom Handler

Implement [`Handler`](../core/handlers.md) to create custom events:

```rust
use disaity::{prelude::*, tokio};

struct Hello;

#[async_trait]
impl Handler for Hello {
    async fn event(&self, ctx: &HandlerCtx<'_>, event: &FullEvent) -> Result<(), Error> {
        let FullEvent::Message { new_message } = event else {
            return Ok(());
        };

        if new_message.content == "hello" {
            new_message.reply(ctx.serenity, "hi!").await?;
        }

        Ok(())
    }
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_handler(Hello).run().await
}
```

Discord sends
[`Serenity's FullEvent`](https://docs.rs/serenity/latest/serenity/client/enum.FullEvent.html).

## Background work

Commands waits `setup`, so don't hold it:

```rust
use disaity::{prelude::*, tokio};

struct Poller;

#[async_trait]
impl Handler for Poller {
    async fn setup(&self, ctx: &HandlerCtx<'_>) -> Result<(), Error> {
        let http = ctx.serenity.http.clone();

        tokio::spawn(async move {
            // poll something, then post with `http`
        });

        Ok(())
    }
}
```
