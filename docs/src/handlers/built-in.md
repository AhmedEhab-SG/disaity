# Built-in Handlers

Are actions that runs when events fire.

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_handlers(Handlers::all()).run().await
}
```

You can chain by `with_handlers(Handlers::new().with(...))` or `with_handler(...)`.

```rust
use disaity::{prelude::*, tokio, StatusHandler};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new().with_handler(StatusHandler).run().await
}
```

| Handler          | Runs on                                            | What it does                                                         |
| ---------------- | -------------------------------------------------- | -------------------------------------------------------------------- |
| `StatusHandler`  | `setup`, once the bot is ready                     | cycles the bot's status through the persona's `status` list,         |
| `WelcomeHandler` | `GuildMemberAddition`, when someone joins a server | mentions them in the server's system rom the persona’s `on_welcome`. |

To handler, see [Custom Handler](./custom.md).
