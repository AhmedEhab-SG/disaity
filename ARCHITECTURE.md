# Architecture

A map of the repo, how layout works. Each crate is discussed in [Guide](https://github.com/AhmedEhab-SG/disaity/SUMMARY.md).

## Crates

```text
                        commands
config → cli → core →   handlers      → disaity
                        subscriptions
```

Each crate builds on the ones before it.

| Crate           | Contains                                                                                                             |
| --------------- | -------------------------------------------------------------------------------------------------------------------- |
| `config`        | the data: `CommandId`, `Category`, personas, bot info and `.env` keys. The defaults are in `default/`                |
| `cli`           | the `bin` and `completions` commands, and finding and downloading ffmpeg and yt-dlp                                  |
| `core`          | `Client`, `Data`, the `Feature` and `Handler` main traits, `CommandMeta`, AI, voice, the database and shared helpers |
| `commands`      | the built-in commands, one folder per category, and `Commands`, which picks them                                     |
| `handlers`      | the built-in event handlers                                                                                          |
| `subscriptions` | the built-in subscriptions, one folder each                                                                          |
| `disaity`       | the crate bots add. It re-exports the others, and has the prelude and the examples                                   |
