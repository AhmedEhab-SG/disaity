# Chat and Assist

Category of commands used to talk to an AI model in the persona's voice.

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_commands(Commands::new().with_category(Category::Chat))
        .run()
        .await
}
```

Some commands like `assist` runs other commands, so it will be useful with
others like using `Category::Manage`.

## What it needs

- An AI provider is a must see [`AI_URL`](../core/ai.md).
