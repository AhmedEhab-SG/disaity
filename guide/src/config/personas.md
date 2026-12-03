# Personas

A persona is who the bot is: its name, how it talks to the AI, the lines it says on events, its embed colors and its statuses. It's a TOML file to be easily configred.

Choose any build-in persona and change it as you like.

```rust
use disaity::prelude::*;

let persona = Persona::new(Preset::Rem);
```

Pass it with `ConfigBuilder::with_persona`, see [Data and Config](../core/data.md).

## Your own persona

Easiest way is to pick a preset and only write what's different:

```toml
# rin.toml
name = "Rin"
summary = "I'm Rin. I play music and answer questions."

[personality]
system = """
You are Rin, a calm librarian. Keep answers short.
Never mention being an AI.
"""

[interactions.events.guild]
on_join_vc = ["I'm here.", "What are we listening to?"]

[[interactions.status]]
name = "the rain"
activity_type = "listening"
```

```rust
use std::path::Path;

use disaity::prelude::*;

let persona = Persona::new(Preset::Emilia).from_file_over(Path::new("rin.toml"))?;
```

Every key you leave out keeps the preset's value. What list you add replaces the whole list.

`Persona::from_file(path)` reads a complete persona instead, with no preset under it. So every key has to be there. Take a look [`personas/`](https://github.com/AhmedEhab-SG/disaity/tree/main/crates/config/default/personas) pick one and copy the keys.

## Keys

| Key                                        | Usage                                                             |
| ------------------------------------------ | ----------------------------------------------------------------- |
| `name`                                     | the bot's name, also how its logs and its database file are named |
| `summary`                                  | a short introduction, wherever the bot presents itself            |
| `personality.system`                       | the system prompt: who the bot is when it talks through AI        |
| `interactions.events.lifecycle.on_ready`   | when the bot comes online                                         |
| `interactions.events.guild.on_welcome`     | greeting a new member                                             |
| `interactions.events.guild.on_join_vc`     | joining a voice channel                                           |
| `interactions.events.guild.on_leave_vc`    | leaving a voice channel                                           |
| `interactions.events.guild.on_error`       | something broke on the bot's side, not the user's                 |
| `interactions.events.dm.on_error`          | something that doesn't work in DMs                                |
| `interactions.events.ai.on_done`           | the AI did what was asked but had nothing to add                  |
| `interactions.events.ai.on_no_answer`      | the AI gave no answer                                             |
| `interactions.events.ai.on_content_filter` | the AI provider blocked the answer                                |
| `interactions.events.ai.on_max_tokens`     | the AI's answer got cut off                                       |
| `interactions.colors.accent`               | the default color for the bot's embeds                            |
| `interactions.colors.primary`              | the main color, for the embeds that present the bot               |
| `interactions.colors.warning`              | anything that asks the user to be careful or to confirm           |
| `interactions.colors.success`              | something that worked                                             |
| `interactions.colors.error`                | something that failed                                             |
| `interactions.status`                      | the statuses the bot rotates through on its profile               |

The built-in commands and handlers pick their lines and colors from these, so changing the persona changes how all of them talk.

Every event key is a list, and each time the bot picks one line at random.

Colors are plain numbers. TOML takes hex, so `accent = 0xE6928C` works.

A status has a `name`, an `activity_type` (`playing`, `listening`, `watching`, `competing` or `streaming`), and a `url` if it's `streaming`.
