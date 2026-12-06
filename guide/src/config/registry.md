# Command Registry

Every built-in command's name, aliases, description and category come from
[`commands.json`](https://github.com/AhmedEhab-SG/disaity/blob/main/crates/config/default/commands.json),
which is built into disaity. You can override parts of it with a file you do.

```json
{
  "play": {
    "keys": ["play", "p", "music"],
    "description": "Plays a song or a playlist."
  },
  "kick": {
    "ai_access": "never"
  }
}
```

```rust
use std::path::Path;

use disaity::{CommandRegistry, prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    let registry = CommandRegistry::new().from_file_over(Path::new("commands.json"))?;

    let data = DataBuilder::new()
        .with_config(ConfigBuilder::new().with_commands_registry(registry).build())
        .build()
        .await?;

    Client::new()
        .with_commands(Commands::new().with_categories([Category::Music, Category::Manage]))
        .with_data(data)
        .run()
        .await
}
```

## What you can change

| Field         | What it does                                                                             |
| ------------- | ---------------------------------------------------------------------------------------- |
| `keys`        | the names it answers to as a prefix command, like `!p`. The slash command keeps its name |
| `description` | its line in `help` and in Discord's slash menu                                           |
| `ai_access`   | `general` lets [AI](../commands/chat.md) run it, `never` hides it from assist            |

The top-level names are the command ids from
[Built-in Commands](../commands/built-in.md). An unknown one is skipped with a
warning. Any other field is an error, so a typo doesn't go unnoticed.

Subcommands can't be overridden yet.

## Entries

For reference, here's `play` as it's built in:

```json
"play": {
  "name": "play",
  "keys": ["play", "p"],
  "category": "music",
  "description": "Play's an audio.",
  "timeout": 40,
  "ai_access": "general",
  "needs": { "bin": ["yt-dlp", "ffmpeg"] },
  "options": [...]
}
```

| Field         | What it's for                                                                                                         |
| ------------- | --------------------------------------------------------------------------------------------------------------------- |
| `name`        | the command's name, the same as its id                                                                                |
| `category`    | `music`, `chat`, `manage`, `subscription` or `other`.                                                                 |
| `timeout`     | how many seconds `play` waits for a song to load                                                                      |
| `needs`       | what the client sets up for it: `ai`, `db`, and `bin` (`ffmpeg`, `yt-dlp`), see [Command Meta](../core/meta.md#needs) |
| `subcommands` | the same fields too for each subcommand, keyed by its function name                                                   |
| `options`     | describes the parameters. (deprecated) options comes from the function will be cleaned up or used `¯\_(ツ)_/¯`        |
