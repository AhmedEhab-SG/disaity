# Handlers

A handler reacts to Discord events: a member joining, a message, someone leaving
a voice channel. Commands are for what users ask for. Handlers are for
everything else.

```rust
#[async_trait]
pub trait Handler: Send + Sync + 'static {
    async fn setup(&self, ctx: &HandlerCtx<'_>) -> Result<(), Error> { Ok(()) }
    async fn event(&self, ctx: &HandlerCtx<'_>, event: &FullEvent) -> Result<(), Error> { Ok(()) }
}
```

To write your own, see [Custom Handler](../handlers/custom.md). The ones that
come with disaity are in [Built-in Handlers](../handlers/built-in.md).

## Methods

Both are empty by default, so a handler only writes the one it needs.

- `setup` runs once, after the bot is ready and the slash commands are
  registered. It's for starting background work, like
  [StatusHandler](../handlers/built-in.md) starting its status loop.
- `event` runs for every Discord event, after poise is done with commands. Match
  the `FullEvent` variants you want and return `Ok(())` for the rest.

## Handler Context

| Field               | What it is                                                           |
| ------------------- | -------------------------------------------------------------------- |
| `ctx.serenity`      | serenity's `Context`, with the HTTP client and the cache             |
| `ctx.shard_manager` | the shard manager, for things like setting the status on every shard |
| `ctx.data`          | the bot's [Data](./data.md)                                          |

`ctx` only lives for the call. Clone what you need out of it before you spawn a
task.
