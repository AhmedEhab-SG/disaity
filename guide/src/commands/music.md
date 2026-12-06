# Music

Category of commands used to play sound, handled by yt-dlp. Built on
[songbird](https://github.com/serenity-rs/songbird).

```rust
use disaity::{prelude::*, tokio};

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Client::new()
        .with_commands(Commands::new().with_category(Category::Music))
        .run()
        .await
}
```

## What it needs

- **ffmpeg and yt-dlp.** `play` needs both. See [Binaries](../cli/binaries.md).
- **Node.js** on your system, which yt-dlp needs for YouTube. (other js runtimes
  will be added)
- **The voice states intent**, On by default. (in case u didnt play with intents
  XD)

## Usage and Behiavors

- a link to a song on YouTube, SoundCloud or Spotify
- a playlist link, will start the first and the rest will be loaded on
  background.
- anything else, which becomes a YouTube search.

Spotify links don't stream from Spotify. It reads the song names from the
Spotify page and searches each one on YouTube.

`play` gives up after the `timeout`, see
[registry entry](../config/registry.md).
