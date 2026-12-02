# Binaries

Music needs two programs that aren't Rust: [ffmpeg](https://ffmpeg.org) and [yt-dlp](https://github.com/yt-dlp/yt-dlp). Disaity looks for them when the bot starts, and can download them for you.

A bot only looks for them if a registered command needs them. Right now that's `play`. A bot without music never asks for them.

## Where it looks

For each program, the first place that has it wins:

1. `DISAITY_FFMPEG` or `DISAITY_YTDLP`, if set. It has to point at the file itself. If it doesn't, disaity prints a warning and keeps looking.
2. Disaity's own copy, in `bin/` inside the bot's home folder:
   - `bin/engines/media/ffmpeg`
   - `bin/providers/youtube/yt-dlp`

   On Windows these end in `.exe`.

3. Your `PATH`.

If none of them has it, `run()` stops with:

```text
yt-dlp was not found: run with `bin install` to download it, or point DISAITY_YTDLP at your own copy
```

With `with_tracing()`, startup prints which copy it picked and where it came from:

```text
✅ yt-dlp (bundled) → /home/you/my-bot/bin/providers/youtube/yt-dlp
```

## The home folder

`bin/` lives in the bot's home folder, which is the first of:

1. `DISAITY_HOME`, if it's set
2. under `cargo run` or `cargo test`, your project's root: the nearest folder with a `Cargo.lock`. In a workspace that's the workspace root, so every bot in it shares one `bin/`
3. the folder the bot's executable is in

While you develop, `bin/` stays in your project folder, so `cargo clean` doesn't delete it and debug and release builds share one copy. A bot you ship runs without cargo, so its `bin/` goes next to the executable. Running `./target/debug/my-bot` yourself counts as without cargo too. Set `DISAITY_HOME` to put it anywhere else, like on a server or in a container.

## Downloading

```sh
cargo run -- -bi            # bin install: download what's missing from bin/
cargo run -- -bu            # bin update: download again over the copies in bin/
cargo run -- -bi ffmpeg     # only one of them
```

`install` skips a program that's already in `bin/`. It still downloads one when you have it on your `PATH`, and that copy wins the search from then on.

`update` only replaces copies in `bin/`. A copy on your `PATH` or behind an override variable is yours, so it tells you to update that one yourself.

Both come from each project's latest release:

| Program | From                                                                       | Goes to                  |
| ------- | -------------------------------------------------------------------------- | ------------------------ |
| ffmpeg  | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds), the GPL build | `bin/engines/media/`     |
| yt-dlp  | [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases/latest)        | `bin/providers/youtube/` |

ffmpeg comes as an archive, which disaity unpacks with `tar`. Linux, macOS and Windows 10 or newer all have it.

## Platforms

|                          | ffmpeg | yt-dlp |
| ------------------------ | ------ | ------ |
| Linux x86_64             | yes    | yes    |
| Linux aarch64            | yes    | yes    |
| Linux armv7              |        | yes    |
| macOS x86_64 and aarch64 |        | yes    |
| Windows x86_64           | yes    | yes    |
| Windows aarch64          | yes    |        |
| Windows x86              |        | yes    |

Where there's no build, install the program yourself and leave it on your `PATH`. On macOS that's `brew install ffmpeg`.

## Using your own build

Put it on your `PATH`, or set `DISAITY_FFMPEG` or `DISAITY_YTDLP` to its full path.

Don't copy it into `bin/` yourself. Anything in there counts as disaity's, and `bin update` writes over it.

## yt-dlp and Node.js

yt-dlp is started with `--js-runtimes node`, because YouTube needs a JavaScript runtime now. Install [Node.js](https://nodejs.org) and make sure `node` is on your `PATH`. Disaity doesn't download it for you.
