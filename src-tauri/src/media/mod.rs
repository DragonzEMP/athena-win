mod artwork;
mod bridge;
mod color;
pub mod hub;
pub mod runtime;
mod secrets;
mod smtc;
mod spotify;
mod ytm;

use serde::{Deserialize, Serialize};

pub use hub::{MediaHub, MediaStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaSource {
    None,
    Spotify,
    Youtube,
    Ytmusic,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub source: MediaSource,
    pub track_id: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub artwork_url: Option<String>,
    pub artwork_path: Option<String>,
    pub accent_color: Option<String>,
    pub duration_ms: Option<u64>,
    pub position_ms: Option<u64>,
    pub is_playing: bool,
    pub updated_at: u64,
    #[serde(default)]
    pub can_play_pause: bool,
    #[serde(default)]
    pub can_skip_next: bool,
    #[serde(default)]
    pub can_skip_previous: bool,
}

impl Default for NowPlaying {
    fn default() -> Self {
        Self {
            source: MediaSource::None,
            track_id: None,
            title: None,
            artist: None,
            album: None,
            artwork_url: None,
            artwork_path: None,
            accent_color: None,
            duration_ms: None,
            position_ms: None,
            is_playing: false,
            updated_at: 0,
            can_play_pause: false,
            can_skip_next: false,
            can_skip_previous: false,
        }
    }
}

pub trait MediaProvider: Send + Sync {
    #[allow(dead_code)]
    fn id(&self) -> MediaSource;
    fn snapshot(&self) -> NowPlaying;
    fn play_pause(&self);
    fn next(&self);
    fn previous(&self);
}