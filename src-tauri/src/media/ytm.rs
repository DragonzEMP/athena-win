use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::RwLock;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::artwork::{self, signature};
use super::color;
use super::secrets;
use super::{MediaProvider, MediaSource, NowPlaying};
use crate::media::runtime;
use crate::media::smtc::now_ms;

const BASE: &str = "http://127.0.0.1:9863/api/v1";
const APP_ID: &str = "athena";
const APP_NAME: &str = "Athena";
const APP_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct YtmToken {
    token: String,
}

pub struct YtmConnector {
    app: AppHandle,
    client: Client,
    snapshot: RwLock<NowPlaying>,
    available: RwLock<bool>,
    connected: RwLock<bool>,
    error: RwLock<Option<String>>,
    token: RwLock<Option<String>>,
}

impl YtmConnector {
    pub fn new(app: AppHandle) -> Arc<Self> {
        Arc::new(Self {
            app,
            client: Client::new(),
            snapshot: RwLock::new(NowPlaying::default()),
            available: RwLock::new(false),
            connected: RwLock::new(false),
            error: RwLock::new(None),
            token: RwLock::new(None),
        })
    }

    pub fn is_available(&self) -> bool {
        *self.available.read()
    }

    pub fn is_connected(&self) -> bool {
        *self.connected.read()
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.read().clone()
    }

    pub fn load_token(&self) {
        if let Ok(Some(t)) = secrets::load_secret::<YtmToken>(&token_path(&self.app)) {
            *self.token.write() = Some(t.token);
            *self.connected.write() = true;
        }
    }

    pub fn start(self: &Arc<Self>) {
        let this = self.clone();
        runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(1));
            loop {
                interval.tick().await;
                this.probe().await;
                if *this.connected.read() {
                    let _ = this.poll_state().await;
                }
            }
        });
        let this_ipc = self.clone();
        runtime::spawn(async move {
            loop {
                if this_ipc.try_ipc().await {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                } else {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            }
        });
    }

    async fn probe(&self) {
        let ok = self
            .client
            .get("http://127.0.0.1:9863/metadata")
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false);
        *self.available.write() = ok;
    }

    pub async fn connect(self: &Arc<Self>) -> Result<(), String> {
        let code_resp = self
            .client
            .post(format!("{BASE}/auth/requestcode"))
            .json(&serde_json::json!({
                "appId": APP_ID,
                "appName": APP_NAME,
                "appVersion": APP_VERSION,
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !code_resp.status().is_success() {
            return Err(format!("requestcode {}", code_resp.status()));
        }
        let code_body: CodeResponse = code_resp.json().await.map_err(|e| e.to_string())?;
        let token_resp = self
            .client
            .post(format!("{BASE}/auth/request"))
            .json(&serde_json::json!({
                "appId": APP_ID,
                "code": code_body.code,
            }))
            .timeout(Duration::from_secs(35))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !token_resp.status().is_success() {
            return Err("YTMDesktop denied or timed out".into());
        }
        let token_body: TokenBody = token_resp.json().await.map_err(|e| e.to_string())?;
        secrets::save_secret(
            &token_path(&self.app),
            &YtmToken {
                token: token_body.token.clone(),
            },
        )
        .map_err(|e| e.to_string())?;
        *self.token.write() = Some(token_body.token);
        *self.connected.write() = true;
        *self.error.write() = None;
        let _ = self.poll_state().await;
        Ok(())
    }

    pub fn disconnect(&self) -> Result<(), String> {
        secrets::delete_secret(&token_path(&self.app)).map_err(|e| e.to_string())?;
        *self.token.write() = None;
        *self.connected.write() = false;
        *self.snapshot.write() = NowPlaying::default();
        Ok(())
    }

    async fn poll_state(&self) -> Result<(), String> {
        let token = self
            .token
            .read()
            .clone()
            .ok_or_else(|| "not connected".to_string())?;
        let resp = self
            .client
            .get(format!("{BASE}/state"))
            .header("Authorization", token)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            *self.connected.write() = false;
            return Err(format!("state {}", resp.status()));
        }
        let state: YtmState = resp.json().await.map_err(|e| e.to_string())?;
        if let Some(mut np) = map_state_basic(&state) {
            if let Some(url) = np.artwork_url.clone() {
                if url.starts_with("data:") {
                    if let Some(b64) = url.split(',').nth(1) {
                        if let Ok(bytes) = base64::Engine::decode(
                            &base64::engine::general_purpose::STANDARD,
                            b64,
                        ) {
                            enrich_artwork(&self.app, &mut np, &bytes);
                        }
                    }
                } else if let Ok(resp) = self.client.get(&url).send().await {
                    if let Ok(bytes) = resp.bytes().await {
                        enrich_artwork(&self.app, &mut np, &bytes);
                    }
                }
            }
            *self.snapshot.write() = np;
        }
        Ok(())
    }

    async fn try_ipc(self: &Arc<Self>) -> bool {
        use tokio::net::windows::named_pipe::ClientOptions;
        let client = match ClientOptions::new().open(r"\\.\pipe\ytmdesktop-ipc") {
            Ok(c) => c,
            Err(_) => return false,
        };
        let mut client = client;
        let version = b"v1";
        let mut packet = Vec::new();
        packet.extend_from_slice(&1i32.to_le_bytes());
        packet.extend_from_slice(&(version.len() as i32).to_le_bytes());
        packet.extend_from_slice(version);
        if client.write_all(&packet).await.is_err() {
            return false;
        }
        let mut buf = vec![0u8; 8192];
        loop {
            match client.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    if n >= 4 {
                        let op = i32::from_le_bytes(buf[0..4].try_into().unwrap());
                        if op == 2 && n > 8 {
                            let len = i32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize;
                            if n >= 8 + len {
                                if let Ok(json) = std::str::from_utf8(&buf[8..8 + len]) {
                                    if let Ok(state) = serde_json::from_str::<YtmState>(json) {
                                        if let Some(np) = map_state_basic(&state) {
                                            *self.snapshot.write() = np;
                                            *self.available.write() = true;
                                        }
                                    }
                                }
                            }
                        }
                        if op == 3 {
                            let _ = client.write_all(&4i32.to_le_bytes()).await;
                        }
                    }
                }
                Err(_) => break,
            }
        }
        true
    }
}

impl MediaProvider for Arc<YtmConnector> {
    fn id(&self) -> MediaSource {
        MediaSource::Ytmusic
    }

    fn snapshot(&self) -> NowPlaying {
        self.snapshot.read().clone()
    }

    fn play_pause(&self) {
        self.send_cmd("playPause", None);
    }

    fn next(&self) {
        self.send_cmd("next", None);
    }

    fn previous(&self) {
        self.send_cmd("previous", None);
    }
}

impl YtmConnector {
    fn send_cmd(&self, command: &str, data: Option<serde_json::Value>) {
        let token = self.token.read().clone();
        let client = self.client.clone();
        let command = command.to_string();
        runtime::spawn(async move {
            let Some(token) = token else { return };
            let body = if let Some(d) = data {
                serde_json::json!({ "command": command, "data": d })
            } else {
                serde_json::json!({ "command": command })
            };
            let _ = client
                .post(format!("{BASE}/command"))
                .header("Authorization", token)
                .json(&body)
                .send()
                .await;
        });
    }
}

fn token_path(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_default()
        .join("secrets")
        .join("ytm.token.bin")
}

fn enrich_artwork(app: &AppHandle, np: &mut NowPlaying, bytes: &[u8]) {
    let title = np.title.clone().unwrap_or_default();
    let artist = np.artist.clone().unwrap_or_default();
    let album = np.album.clone().unwrap_or_default();
    let sig = signature(&[&title, &artist, &album]);
    if let Ok(path) = artwork::write_cached(app, &sig, bytes) {
        np.artwork_path = Some(path.to_string_lossy().into_owned());
        if let Some(hex) = color::accent_from_image_bytes(bytes) {
            np.accent_color = Some(hex);
        }
    }
}

fn map_state_basic(state: &YtmState) -> Option<NowPlaying> {
    let video = state.video.as_ref()?;
    let title = video.title.clone().unwrap_or_default();
    if title.is_empty() {
        return None;
    }
    let artist = video
        .author
        .clone()
        .or_else(|| video.artists.as_ref().and_then(|a| a.first().cloned()))
        .unwrap_or_default();
    let album = video.album.clone().unwrap_or_default();
    let track_state = state.player.track_state.unwrap_or(0);
    let is_playing = track_state == 1;
    let progress_s = state.player.video_progress.unwrap_or(0.0);
    let duration_s = video.duration_seconds.unwrap_or(0.0);
    let mut np = NowPlaying {
        source: MediaSource::Ytmusic,
        track_id: video.id.clone().or(video.video_id.clone()),
        title: Some(title.clone()),
        artist: Some(artist.clone()),
        album: Some(album.clone()),
        duration_ms: if duration_s > 0.0 {
            Some((duration_s * 1000.0) as u64)
        } else {
            None
        },
        position_ms: Some((progress_s * 1000.0) as u64),
        is_playing,
        updated_at: now_ms(),
        can_play_pause: true,
        can_skip_next: true,
        can_skip_previous: true,
        ..Default::default()
    };
    if let Some(thumbs) = &video.thumbnails {
        if let Some(url) = thumbs.last().and_then(|t| t.url.clone()) {
            np.artwork_url = Some(url);
        }
    }
    Some(np)
}

#[derive(Debug, Deserialize)]
struct CodeResponse {
    code: String,
}

#[derive(Debug, Deserialize)]
struct TokenBody {
    token: String,
}

#[derive(Debug, Deserialize)]
struct YtmState {
    player: YtmPlayer,
    video: Option<YtmVideo>,
}

#[derive(Debug, Deserialize)]
struct YtmPlayer {
    #[serde(rename = "trackState")]
    track_state: Option<i32>,
    #[serde(rename = "videoProgress")]
    video_progress: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct YtmVideo {
    title: Option<String>,
    author: Option<String>,
    artists: Option<Vec<String>>,
    album: Option<String>,
    id: Option<String>,
    #[serde(rename = "videoId")]
    video_id: Option<String>,
    #[serde(rename = "durationSeconds")]
    duration_seconds: Option<f64>,
    thumbnails: Option<Vec<YtmThumb>>,
}

#[derive(Debug, Deserialize)]
struct YtmThumb {
    url: Option<String>,
}