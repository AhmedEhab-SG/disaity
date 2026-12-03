# Commands

An interface for bot needs.

Bots can run commands by default:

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

## Manual install

```sh
cargo install --git https://github.com/AhmedEhab-SG/disaity disaity-cli
```

Commands will be like:

```sh
disaity bin install --path /srv/my-bot
DISAITY_HOME=/srv/my-bot disaity bin update
```
