# Built-in Commands

Pick commands by id, as specific category or all of them:

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_commands(
            Commands::new()
                .with_category(Category::Music)
                .with_ids([CommandId::Help, CommandId::Kick]),
        )
        .run()
        .await
}
```

`Commands::all()` is every category.

Every command is both a slash command and a prefix command, under any of its
keys. `/play`, `!play` and `!p` are the same thing.

The id of each command is enum, like `CommandId::MoveMember`.

## Music

| Command            | Keys            | What it does                                                  |
| ------------------ | --------------- | ------------------------------------------------------------- |
| `play <song>`      | `play`, `p`     | joins your channel and plays a link, a playlist or a search   |
| `pause`            | `pause`, `ps`   | pauses                                                        |
| `resume`           | `resume`, `r`   | resumes                                                       |
| `skip`             | `skip`, `s`     | skips the current song                                        |
| `stop`             | `stop`, `st`    | stops and empties the queue                                   |
| `queue`            | `queue`, `q`    | shows the queue                                               |
| `clear`            | `clear`, `c`    | empties the queue but keeps the current song                  |
| `shuffle`          | `shuffle`, `sh` | shuffles the queue                                            |
| `jump <number>`    | `jump`, `jp`    | jumps to that song in the queue                               |
| `seek <time>`      | `seek`, `sk`    | seeks in the current song: `90`, `1:30`, `1:02:30` or `1m30s` |
| `repeat [mode]`    | `repeat`, `rp`  | `song`, `toggle` or `disable`                                 |
| `volume <percent>` | `volume`, `v`   | from 0 to 200                                                 |

These need ffmpeg and yt-dlp, see [Music](music.md).

## Chat

| Command            | Keys           | What it does                                 |
| ------------------ | -------------- | -------------------------------------------- |
| `ask <text>`       | `ask`, `a`     | answers as the persona                       |
| `assist <request>` | `assist`, `ai` | runs the bot's commands for a casual request |

Both need [`AI_URL`](../core/ai.md), see [Chat and Assist](chat.md).

## Manage

| Command                          | Keys                             | What it does                                 | Permission   |
| -------------------------------- | -------------------------------- | -------------------------------------------- | ------------ |
| `kick <member> <reason>`         | `kick`, `k`                      | kicks them, with the reason in the audit log | Kick Members |
| `move_member <member> <channel>` | `move_member`, `mv`              | moves them to another voice channel          | Move Members |
| `role add <member> <role>`       | `role`, `rl` then `add`, `a`     | gives them the role                          | Manage Roles |
| `role remove <member> <role>`    | `role`, `rl` then `remove`, `rm` | takes the role away                          | Manage Roles |

Both you and the bot need the permission. Discord's own rules are checked first:
nobody can act on themselves, the bot or the server owner, or on anyone whose
top role is at or above theirs or the bot's. A role has to sit below both your
top role and the bot's.

## Other

| Command | Keys         | What it does                         |
| ------- | ------------ | ------------------------------------ |
| `help`  | `help`, `h`  | a menu of every command, by category |
| `join`  | `join`, `j`  | joins your voice channel             |
| `leave` | `leave`, `l` | leaves it                            |
| `ping`  | `ping`, `pg` | `Pong!`                              |

## Subscription

A group of comands and handlers, its not part of `Commands`. See
[Subscriptions](../subscriptions/built-in.md).
