mod cache;
mod lrclib;
pub mod normalize;
mod parse;

use std::sync::Arc;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::media::NowPlaying;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsQuery {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LyricsSource {
    Lrclib,
    Lrc,
    Plain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub words: Option<Vec<LyricWord>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricTimeline {
    pub source: LyricsSource,
    pub has_word_sync: bool,
    pub lines: Vec<LyricLine>,
}

pub struct LyricsService {
    app: AppHandle,
    client: lrclib::LrclibClient,
    current: RwLock<LyricTimeline>,
    current_key: RwLock<String>,
}

impl LyricsService {
    pub fn new(app: AppHandle) -> Arc<Self> {
        Arc::new(Self {
            app,
            client: lrclib::LrclibClient::new(),
            current: RwLock::new(empty_timeline()),
            current_key: RwLock::new(String::new()),
        })
    }

    pub fn timeline(&self) -> LyricTimeline {
        self.current.read().clone()
    }

    pub async fn on_track_changed(&self, np: NowPlaying) -> Result<(), String> {
        let title = np.title.unwrap_or_default();
        let artist = np.artist.unwrap_or_default();
        if title.is_empty() {
            return Ok(());
        }
        let album = np.album;
        let duration_ms = np.duration_ms.filter(|ms| *ms > 0);
        let duration_s = duration_ms.map(|ms| ms / 1000);
        let key = cache::cache_key_raw(&title, &artist, duration_s);
        if key == *self.current_key.read() {
            return Ok(());
        }
        if let Ok(Some(cached)) = cache::load_cached(&self.app, &key) {
            *self.current.write() = cached.clone();
            *self.current_key.write() = key;
            let _ = self.app.emit("lyrics-changed", &cached);
            return Ok(());
        }
        let query = LyricsQuery {
            title: title.clone(),
            artist: artist.clone(),
            album: album.clone(),
            duration_ms,
        };
        let fetched = self.client.fetch(&query).await;
        let timeline = fetched.unwrap_or_else(empty_timeline);
        let _ = cache::save_cached(&self.app, &key, &timeline);
        *self.current.write() = timeline.clone();
        *self.current_key.write() = key;
        let _ = self.app.emit("lyrics-changed", &timeline);
        Ok(())
    }
}

fn empty_timeline() -> LyricTimeline {
    LyricTimeline {
        source: LyricsSource::Plain,
        has_word_sync: false,
        lines: vec![],
    }
}