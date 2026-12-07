# Built-in Subscriptions

A group of persistent handlers with subcommands that run in the background.

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_subscriptions(Subscriptions::all())
        .run()
        .await
}
```

You can chain by `with_subscriptions(Subscriptions::new().with(...))` or
`with_subscription(...)`.

## How they work

Every subscription is a command with the same three subcommands under it:

| Command         | What it does                                   |
| --------------- | ---------------------------------------------- |
| `<name> set`    | signs this server up, and picks where it posts |
| `<name> clear`  | stops it for this server                       |
| `<name> status` | shows what this server signed up with          |

Each of these remembers which servers signed up, so it needs a database. Set
[`DB_PATH`](../environment.md).

| Subscription            | Command      | What it posts       |
| ----------------------- | ------------ | ------------------- |
| `FreeGamesSubscription` | `free_games` | free game giveaways |
