use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::RwLock;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::bridge::BridgeServer;
use super::smtc::{interpolated_ms, SmtcProvider};
use super::spotify::SpotifyConnector;
use super::ytm::YtmConnector;
use super::{MediaProvider, MediaSource, NowPlaying};
use crate::lyrics::LyricsService;
use crate::media::runtime;
use crate::settings::SettingsStore;

pub struct MediaHub {
    app: AppHandle,
    active: RwLock<NowPlaying>,
    last_track_key: RwLock<String>,
    last_emit: RwLock<Instant>,
    smtc: SmtcProvider,
    spotify: Arc<SpotifyConnector>,
    ytm: Arc<YtmConnector>,
    bridge: Arc<BridgeServer>,
    lyrics: Arc<LyricsService>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStatus {
    pub smtc: bool,
    pub spotify: SpotifyStatus,
    pub ytm: YtmStatus,
    pub bridge: BridgeStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyStatus {
    pub connected: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YtmStatus {
    pub available: bool,
    pub connected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeStatus {
    pub clients: usize,
}

impl MediaHub {
    pub fn start(
        app: AppHandle,
        settings: Arc<SettingsStore>,
        lyrics: Arc<LyricsService>,
    ) -> Arc<Self> {
        let smtc = SmtcProvider::start(app.clone());
        let spotify = SpotifyConnector::new(app.clone(), settings);
        spotify.load_tokens_on_start();
        spotify.start_polling();
        let ytm = YtmConnector::new(app.clone());
        ytm.load_token();
        ytm.start();
        let bridge = BridgeServer::new();
        bridge.start();

        let hub = Arc::new(Self {
            app: app.clone(),
            active: RwLock::new(NowPlaying::default()),
            last_track_key: RwLock::new(String::new()),
            last_emit: RwLock::new(Instant::now()),
            smtc,
            spotify,
            ytm,
            bridge,
            lyrics,
        });

        let hub_bg = hub.clone();
        runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            loop {
                interval.tick().await;
                hub_bg.tick();
            }
        });

        hub
    }

    fn tick(&self) {
        let spotify_connected = self.spotify.is_connected();
        let candidates = [
            self.spotify.snapshot(),
            self.ytm.snapshot(),
            self.bridge.snapshot(),
            self.smtc.snapshot(),
        ];
        let picked = pick_active(&candidates, spotify_connected);
        let prev_key = self.last_track_key.read().clone();
        let track_key = track_signature(&picked);
        let track_changed = track_key != prev_key && !track_key.is_empty();
        let prev = self.active.read().clone();
        let play_changed = prev.is_playing != picked.is_playing;
        let meta_changed = prev.artwork_path != picked.artwork_path
            || prev.accent_color != picked.accent_color;
        let seek_detected = position_seek_detected(&prev, &picked);

        let mut merged = picked.clone();
        if !track_changed && !play_changed && !seek_detected {
            merged.position_ms = prev.position_ms;
            merged.updated_at = prev.updated_at;
        }
        *self.active.write() = merged.clone();

        if track_changed || play_changed || meta_changed || seek_detected {
            *self.last_track_key.write() = track_key.clone();
            *self.last_emit.write() = Instant::now();
            let _ = self.app.emit("now-playing", &merged);
            if let Some(accent) = &picked.accent_color {
                let _ = self.app.emit("accent-changed", serde_json::json!({ "hex": accent }));
            }
            if track_changed && merged.title.is_some() {
                let lyrics = self.lyrics.clone();
                let np = merged.clone();
                runtime::spawn(async move {
                    let _ = lyrics.on_track_changed(np).await;
                });
            }
        }
    }

    pub fn now_playing(&self) -> NowPlaying {
        self.active.read().clone()
    }

    pub fn status(&self) -> MediaStatus {
        MediaStatus {
            smtc: true,
            spotify: SpotifyStatus {
                connected: self.spotify.is_connected(),
            },
            ytm: YtmStatus {
                available: self.ytm.is_available(),
                connected: self.ytm.is_connected(),
                error: self.ytm.last_error(),
            },
            bridge: BridgeStatus {
                clients: self.bridge.client_count(),
            },
        }
    }

    pub fn play_pause(&self) {
        route_transport(self).play_pause();
    }

    pub fn next(&self) {
        route_transport(self).next();
    }

    pub fn previous(&self) {
        route_transport(self).previous();
    }

    pub async fn spotify_connect(&self) -> Result<(), String> {
        self.spotify.connect().await
    }

    pub fn spotify_disconnect(&self) -> Result<(), String> {
        self.spotify.disconnect()
    }

    pub async fn ytm_connect(&self) -> Result<(), String> {
        self.ytm.connect().await
    }

    pub fn ytm_disconnect(&self) -> Result<(), String> {
        self.ytm.disconnect()
    }
}

fn route_transport(hub: &MediaHub) -> TransportTarget<'_> {
    let np = hub.active.read().clone();
    match np.source {
        MediaSource::Spotify if hub.spotify.is_connected() => {
            TransportTarget::Spotify(&hub.spotify)
        }
        MediaSource::Ytmusic if hub.ytm.is_connected() => TransportTarget::Ytm(&hub.ytm),
        MediaSource::Youtube if hub.bridge.snapshot().title.is_some() => TransportTarget::Bridge,
        _ => TransportTarget::Smtc(&hub.smtc),
    }
}

enum TransportTarget<'a> {
    Spotify(&'a Arc<SpotifyConnector>),
    Ytm(&'a Arc<YtmConnector>),
    Bridge,
    Smtc(&'a SmtcProvider),
}

impl TransportTarget<'_> {
    fn play_pause(&self) {
        match self {
            Self::Spotify(p) => p.play_pause(),
            Self::Ytm(p) => p.play_pause(),
            Self::Bridge => {}
            Self::Smtc(p) => p.play_pause(),
        }
    }

    fn next(&self) {
        match self {
            Self::Spotify(p) => p.next(),
            Self::Ytm(p) => p.next(),
            Self::Bridge => {}
            Self::Smtc(p) => p.next(),
        }
    }

    fn previous(&self) {
        match self {
            Self::Spotify(p) => p.previous(),
            Self::Ytm(p) => p.previous(),
            Self::Bridge => {}
            Self::Smtc(p) => p.previous(),
        }
    }
}

fn pick_active(candidates: &[NowPlaying], spotify_connected: bool) -> NowPlaying {
    let mut playing: Vec<&NowPlaying> = candidates
        .iter()
        .filter(|c| c.title.is_some() && c.is_playing)
        .collect();

    playing.sort_by_key(|c| priority(c, spotify_connected));
    if let Some(&p) = playing.first() {
        return p.clone();
    }

    let mut paused: Vec<&NowPlaying> = candidates
        .iter()
        .filter(|c| c.title.is_some())
        .collect();
    paused.sort_by_key(|c| priority(c, spotify_connected));
    paused
        .first()
        .cloned()
        .cloned()
        .unwrap_or_else(NowPlaying::default)
}

fn priority(np: &NowPlaying, spotify_connected: bool) -> u8 {
    match np.source {
        MediaSource::Spotify if spotify_connected => 0,
        MediaSource::Ytmusic => 1,
        MediaSource::Youtube => 2,
        MediaSource::Spotify => 4,
        MediaSource::System => 3,
        MediaSource::None => 9,
    }
}

fn track_signature(np: &NowPlaying) -> String {
    format!(
        "{:?}|{}|{}|{}",
        np.source,
        np.track_id.as_deref().unwrap_or(""),
        np.title.as_deref().unwrap_or(""),
        np.artist.as_deref().unwrap_or("")
    )
}

const POSITION_SEEK_THRESHOLD_MS: u64 = 3_000;

fn position_seek_detected(prev: &NowPlaying, picked: &NowPlaying) -> bool {
    if prev.track_id != picked.track_id {
        return false;
    }
    let expected = interpolated_ms(prev);
    let reported = picked.position_ms.unwrap_or(0);
    expected.abs_diff(reported) > POSITION_SEEK_THRESHOLD_MS
}