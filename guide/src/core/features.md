# Features

A feature is a bundle of commands and handlers. It's the main treat `Command`, `Handler` and `AsSubscription` inherits.

```rust
pub trait Feature: Send + Sync + 'static {
    fn enabled(&self, config: &Config) -> bool { true }
    fn commands(&self, data: &Data) -> Vec<Command<Data, Error>> { Vec::new() }
    fn handlers(&self) -> Vec<Arc<dyn Handler>> { Vec::new() }
}
```

## FeatureBuilder

Holds commands, handlers, and a gate that decides when it's on:

```rust
use disaity::{prelude::*, tokio};

/// say hi
#[command(crate = "disaity::poise", slash_command, prefix_command)]
async fn hi(ctx: Context<'_>) -> Result<(), Error> {
    say!(ctx, "hi!");
    Ok(())
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    // only the Rem bot gets this
    let greetings = FeatureBuilder::new()
        .with_command(hi)
        .with_gate(|config| config.persona.name == "Rem");

    Client::new().with_feature(greetings).run().await
}
```

`with_command` takes the function itself, `hi` and not called.

Use gate when several bots share code, or for turning something off from the config.

## Commands from features

`with_command` go through the [command registry](../config/registry.md). If a command's name matches a built-in id, it takes that entry's name, aliases, description and needs only.

`with_raw_commands` skips the registry.

## Subscriptions

Is a feature with parent command and `set`, `clear` and `status` as sub with handlers.

```rust
pub trait SubscriptionModule: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn set(&self) -> Command<Data, Error>;
    fn clear(&self) -> Command<Data, Error>;
    fn status(&self) -> Command<Data, Error>;
    fn handlers(&self) -> Vec<Arc<dyn Handler>>;
    fn enabled(&self, config: &Config) -> bool { true }
    fn needs(&self) -> Needs { /* a database */ }
}
```

- builds the parent command, name it with `name()`, and create [subcommands](../commands/custom.md).
- adds `needs()` to the parent's [meta](meta.md#needs), a database unless you change it
- create handlers [handlers](../handlers/custom.md) and pass it then control them.

To write one, see [Custom Subscription](../subscriptions/custom.md). You can use aslo [Built-in Subscriptions](../subscriptions/built-in.md).
