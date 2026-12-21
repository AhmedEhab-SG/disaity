// TODO(songbird next): songbird's `YoutubeDl` fetches the stream as soon as yt-dlp answers, so
// YouTube's pre-roll wait gets it a 403 (serenity-rs/songbird#317 fixed it, closed unmerged).
// Once its `YoutubeDlOutput` has `available_at` and `YoutubeDl` waits for it, this file goes:
// `resolver.rs` builds songbird's `YoutubeDl` again (below), then drop `mod ytdlp;` and core's
// tokio `process` feature. Keep `PRELOAD_LEAD`, the wait is still there, inside songbird.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Client;
use serde::Deserialize;
use serenity::async_trait;
use songbird::input::{
    AudioStream, AudioStreamError, AuxMetadata, Compose, Input, YoutubeDl, core::io::MediaSource,
    metadata::YoutubeDlOutput,
};
use tokio::{process::Command, time::sleep};

/// songbird's [`YoutubeDl`], but it waits until YouTube lets the stream play.
///
/// YouTube holds a stream back for as long as its pre-roll ad would run, and
/// the stream URL answers 403 until then. yt-dlp reports that moment as
/// `available_at` and waits for it when it downloads; songbird fetches at once,
/// so the track errored before it played a sound.
pub(super) struct YtDlp {
    inner: YoutubeDl<'static>,
    program: &'static str,
    query: String,
    args: Vec<String>,
}

/// One line of `yt-dlp -j`: what songbird reads, and when the stream opens.
#[derive(Deserialize)]
struct Output {
    #[serde(flatten)]
    stream: YoutubeDlOutput,
    available_at: Option<f64>,
}

impl YtDlp {
    /// songbird's format, so the stream matches the metadata it read.
    const FORMAT: &str = "ba[abr>0][vcodec=none]/best";

    /// Longest a track waits, whatever yt-dlp reports.
    const MAX_WAIT: Duration = Duration::from_secs(60);

    pub(super) fn new(
        program: &'static str,
        http: Client,
        query: String,
        search: bool,
        args: Vec<String>,
    ) -> Self {
        let (inner, query) = if search {
            let inner = YoutubeDl::new_search_ytdl_like(program, http, query.clone());
            (inner, format!("ytsearch1:{query}"))
        } else {
            (
                YoutubeDl::new_ytdl_like(program, http, query.clone()),
                query,
            )
        };

        Self {
            inner: inner.user_args(args.clone()),
            program,
            query,
            args,
        }
    }

    /// Runs yt-dlp for a fresh stream URL, the way songbird's `query` does.
    async fn query(&self) -> Result<Output, AudioStreamError> {
        let output = Command::new(self.program)
            .args(&self.args)
            .args(["-j", &self.query, "-f", Self::FORMAT, "--no-playlist"])
            .output()
            .await
            .map_err(|e| AudioStreamError::Fail(Box::new(e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);

            return Err(AudioStreamError::Fail(
                format!("{} failed: {}", self.program, stderr.trim()).into(),
            ));
        }

        let line = output
            .stdout
            .split(|&b| b == b'\n')
            .find(|line| !line.is_empty())
            .ok_or_else(|| {
                AudioStreamError::Fail(format!("no results found for '{}'", self.query).into())
            })?;

        serde_json::from_slice(line).map_err(|e| AudioStreamError::Fail(Box::new(e)))
    }

    async fn wait_until(available_at: Option<f64>) {
        let Some(at) = available_at.and_then(|at| Duration::try_from_secs_f64(at).ok()) else {
            return;
        };

        if let Ok(left) = (UNIX_EPOCH + at).duration_since(SystemTime::now()) {
            sleep(left.min(Self::MAX_WAIT)).await;
        }
    }
}

#[async_trait]
impl Compose for YtDlp {
    fn create(&mut self) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        Err(AudioStreamError::Unsupported)
    }

    async fn create_async(
        &mut self,
    ) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        let output = self.query().await?;

        Self::wait_until(output.available_at).await;

        self.inner.get_stream(&output.stream).await
    }

    fn should_create_async(&self) -> bool {
        true
    }

    async fn aux_metadata(&mut self) -> Result<AuxMetadata, AudioStreamError> {
        self.inner.aux_metadata().await
    }
}

impl From<YtDlp> for Input {
    fn from(src: YtDlp) -> Self {
        Input::Lazy(Box::new(src))
    }
}

// // in resolver.rs, songbird's own source again
// use songbird::{
//     input::{Input, YoutubeDl},
//     tracks::Track,
// };
//
// use super::{TrackMetadata, playlist::ListedMeta, spotify::Spotify};
//
// fn source(&self, query: String, search: bool) -> Result<YoutubeDl<'static>, Error> {
//     let ytdlp = Binaries::ytdlp()?.program();
//
//     let src = if search {
//         YoutubeDl::new_search_ytdl_like(ytdlp, self.http.clone(), query)
//     } else {
//         YoutubeDl::new_ytdl_like(ytdlp, self.http.clone(), query)
//     };
//
//     Ok(src.user_args(Binaries::ytdlp_args()))
// }
