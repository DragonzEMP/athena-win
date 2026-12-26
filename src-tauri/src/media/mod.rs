#![allow(dead_code)]

use serde::{Deserialize, Serialize};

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
    pub duration_ms: Option<u64>,
    pub position_ms: Option<u64>,
    pub is_playing: bool,
    pub updated_at: u64,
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
            duration_ms: None,
            position_ms: None,
            is_playing: false,
            updated_at: 0,
        }
    }
}

pub trait MediaProvider: Send + Sync {
    fn id(&self) -> MediaSource;
    fn snapshot(&self) -> NowPlaying;
}

/// MVP placeholder — future Spotify / YTM bridge implementations plug in here.
pub struct NullMediaProvider;

impl MediaProvider for NullMediaProvider {
    fn id(&self) -> MediaSource {
        MediaSource::None
    }

    fn snapshot(&self) -> NowPlaying {
        NowPlaying::default()
    }
}