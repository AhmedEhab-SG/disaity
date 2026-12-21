mod playlist;
mod resolver;
mod spotify;
mod ytdlp;

use std::{sync::Arc, time::Duration};

use songbird::Call;
use tokio::sync::Mutex;

use super::{super::errors::Error, Utils};

use playlist::Playlist;
use resolver::{ResolvedTrack, TrackResolver};

/// What `Utils::play` put in the queue. The rest of a playlist may still be
/// resolving in the background.
pub struct Queued {
    pub first_title: String,
    pub total: usize,
}

#[derive(Debug, Clone)]
pub struct TrackMetadata {
    pub title: String,
    pub url: String,
    pub thumbnail: String,
    pub duration: Option<Duration>,
    pub request_by: String,
    pub request_by_avatar: String,
    pub author: String,
    pub provider_logo_url: String,
}

/// Songs of one request: `ready` can be queued now, `pending` still needs its
/// own yt-dlp lookup.
#[derive(Default)]
struct Batch {
    ready: Vec<ResolvedTrack>,
    pending: Vec<String>,
}

impl Utils<'_> {
    /// Queues `song` and returns as soon as something can play. For playlists,
    /// songs that still need a lookup keep loading in the background.
    pub async fn play(&self, song: String, call: Arc<Mutex<Call>>) -> Result<Queued, Error> {
        let resolver = TrackResolver::new(self.ctx);

        let mut batch = if Playlist::is_list(&song) {
            Playlist::load(&resolver, &song).await?
        } else {
            Batch::default()
        };

        // Not a playlist, or nothing in it could be loaded: play it as one song.
        if batch.ready.is_empty() {
            batch.ready.push(resolver.resolve(song).await?);
        }

        let queued = Queued {
            first_title: batch.ready[0].1.title.clone(),
            total: batch.ready.len() + batch.pending.len(),
        };

        let mut call_lock = call.lock().await;

        for (track, info) in batch.ready {
            TrackResolver::enqueue(&mut call_lock, track, &info);
        }

        drop(call_lock);

        if !batch.pending.is_empty() {
            tokio::spawn(resolver.enqueue_rest(batch.pending, call));
        }

        Ok(queued)
    }
}
