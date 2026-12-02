# Commands

Every bot built with disaity is also the `disaity` command. When the program starts with arguments, `run()` handles them and exits, without connecting to Discord.

```sh
cargo run -- -bi      # while developing, `--` passes the rest through cargo
./my-bot -bi          # a built bot takes them directly
```

| Command               | Short | What it does                                                              |
| --------------------- | ----- | ------------------------------------------------------------------------- |
| `bin install [names]` | `-bi` | downloads ffmpeg and yt-dlp into `bin/`, skipping what's already there    |
| `bin update [names]`  | `-bu` | downloads them again over the copies in `bin/`                            |
| `completions <shell>` |       | prints tab completion for `bash`, `zsh`, `fish`, `elvish` or `powershell` |
| `--version`           | `-V`  | prints the version                                                        |
| `--help`              | `-h`  | prints the help                                                           |

`names` is `ffmpeg`, `yt-dlp`, or both. Leave it out for both:

```sh
cargo run -- -bi yt-dlp
```

[Binaries](binaries.md) explains where `bin/` is and what `update` leaves alone.

This also means your bot can't take command line flags of its own yet. An argument that isn't a disaity command stops the program with an error.

## On its own

To download binaries for a bot you deploy somewhere else, install the command by itself:

```sh
cargo install --git https://github.com/AhmedEhab-SG/disaity disaity-cli
```

That gives you `disaity`. On its own it doesn't know where your bot is, so tell it with `--path`, or with `DISAITY_HOME`:

```sh
disaity bin install --path /srv/my-bot
DISAITY_HOME=/srv/my-bot disaity bin update
```

Either way, the downloads go in `/srv/my-bot/bin/`. Inside a bot, `--path` is refused, since a bot's `bin/` is always in its own home folder.

## Logs

The CLI prints its own progress, with a progress bar for each download. `RUST_LOG` replaces its filter, like `RUST_LOG=debug`.
