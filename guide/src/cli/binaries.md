# Binaries

Bots search for bins at startup, if a registered command needs them.

## Music

They needs two programs [ffmpeg](https://ffmpeg.org) and [yt-dlp](https://github.com/yt-dlp/yt-dlp).

They get looked at from `bin/` folder or if installed on the system, if both present will load from the folder and could be overwrite by `.env`. Order by:

1. `DISAITY_FFMPEG` or `DISAITY_YTDLP`
2. CLI copy, in `bin/` inside the bot's folder
3. Your `PATH`.

You can also pass a custom location for bin throw `DISAITY_HOME` which overwrite the root location.

## Downloading

```sh
cargo run -- -bia [all or pass target]      # bin install: download what's missing from bin/
cargo run -- -bu  [all or pass target]      # bin update: download again over the copies in bin/
```

Both come from each project's latest release:

| Program | From                                                                       | Path                     |
| ------- | -------------------------------------------------------------------------- | ------------------------ |
| ffmpeg  | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds), the GPL build | `bin/engines/media/`     |
| yt-dlp  | [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases/latest)        | `bin/providers/youtube/` |

Your platform must be supported check on the target repo if it didn't get download.

yt-dlp needs [Nodejs runtime](https://nodejs.org/en) (other js runtimes will be added see [roadmap](https://github.com/AhmedEhab-SG/disaity/tree/main/ROADMAP.md).
