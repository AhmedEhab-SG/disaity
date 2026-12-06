# Environment

Setting added in `.env` file or on the shell. Take a look at
[`.env.example`](https://github.com/AhmedEhab-SG/disaity/blob/main/.env.example)
to copy from.

## Keys

| Key              | Needed when                                                  | What it holds                                                                                                                                            |
| ---------------- | ------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `CLIENT_TOKEN`   | always                                                       | the bot token from the Discord Developer Portal                                                                                                          |
| `AI_URL`         | a command that uses AI is registered, like `ask` or `assist` | which model to talk to, see [AI](core/ai.md)                                                                                                             |
| `DB_PATH`        | a command that saves data is registered, like `free_games`   | a folder. Each bot keeps its data in `<DB_PATH>/<persona name>.db`                                                                                       |
| `LOG_LEVEL`      | you called `with_tracing()`                                  | `trace`, `debug`, `info`, `warn` or `error`. Unset means no logs                                                                                         |
| `RUST_LOG`       | you'd rather write the filter yourself                       | replaces `LOG_LEVEL` completely, in [tracing's filter syntax](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html) |
| `DISAITY_HOME`   | optional                                                     | the folder that holds `bin/`. Defaults to the project root under `cargo run`, else the executable's folder, see [Binaries](cli/binaries.md)              |
| `DISAITY_FFMPEG` | optional                                                     | the path to your own ffmpeg, used instead of searching                                                                                                   |
| `DISAITY_YTDLP`  | optional                                                     | the path to your own yt-dlp, used instead of searching                                                                                                   |

Some key can be required when commands needs them like with `AI_URL` and
[`chat`](./commands/chat.md) cattegory.

```text
an AI feature is registered but AI_URL is not set
```

## Other key names

To run multi bots from one `.env`, give the other custom key:

```rust
use disaity::prelude::*;

let env = Env::new()
    .with_client_token("CLIENT_TOKEN_ALT")
    .with_ai_url("AI_URL_ALT")
    .with_db_path("DB_PATH_ALT");
```

Then pass the result to `ConfigBuilder::with_env`, see
[Data and Config](./core/data.md).

> [!TIP]
>
> Bots can share one `DB_PATH`, you dont need to set `.with_db_path("DB_PATH")`
> as long as their personas have different names.
