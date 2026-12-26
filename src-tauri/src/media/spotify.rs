use std::sync::Arc;
use std::time::Duration;

use parking_lot::RwLock;
use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{oneshot, Mutex};

use super::artwork::{self, signature};
use super::color;
use super::secrets::{self, SpotifyTokens};
use super::{MediaProvider, MediaSource, NowPlaying};
use crate::media::runtime;
use crate::media::smtc::now_ms;
use crate::settings::SettingsStore;

const REDIRECT_HOST: &str = "127.0.0.1";
const REDIRECT_PORT: u16 = 4180;
const REDIRECT_PATH: &str = "/callback";
const SCOPES: &str = "user-read-currently-playing user-read-playback-state user-modify-playback-state";

pub struct SpotifyConnector {
    app: AppHandle,
    settings: Arc<SettingsStore>,
    client: Client,
    snapshot: RwLock<NowPlaying>,
    connected: RwLock<bool>,
    oauth_rx: Mutex<Option<oneshot::Sender<Result<(), String>>>>,
}

impl SpotifyConnector {
    pub fn new(app: AppHandle, settings: Arc<SettingsStore>) -> Arc<Self> {
        Arc::new(Self {
            app,
            settings,
            client: Client::new(),
            snapshot: RwLock::new(NowPlaying::default()),
            connected: RwLock::new(false),
            oauth_rx: Mutex::new(None),
        })
    }

    pub fn is_connected(&self) -> bool {
        *self.connected.read()
    }

    pub fn load_tokens_on_start(&self) {
        if secrets::load_secret::<SpotifyTokens>(&token_path(&self.app))
            .ok()
            .flatten()
            .is_some()
        {
            *self.connected.write() = true;
        }
    }

    pub fn start_polling(self: &Arc<Self>) {
        let this = self.clone();
        runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(1500));
            loop {
                interval.tick().await;
                if !*this.connected.read() {
                    if secrets::load_secret::<SpotifyTokens>(&token_path(&this.app)).ok().flatten().is_some()
                    {
                        *this.connected.write() = true;
                    } else {
                        continue;
                    }
                }
                let _ = this.poll_once().await;
            }
        });
    }

    async fn poll_once(self: &Arc<Self>) -> Result<(), String> {
        let mut tokens = load_tokens(&self.app)?;
        if now_ms() + 30_000 >= tokens.expires_at_ms {
            tokens = refresh_tokens(self, &tokens).await?;
        }
        let resp = self
            .client
            .get("https://api.spotify.com/v1/me/player")
            .bearer_auth(&tokens.access_token)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(());
        }
        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            *self.connected.write() = false;
            return Err("spotify unauthorized".into());
        }
        if !resp.status().is_success() {
            return Err(format!("spotify status {}", resp.status()));
        }
        let body: SpotifyPlayer = resp.json().await.map_err(|e| e.to_string())?;
        let np = map_player(self, &body).await?;
        *self.snapshot.write() = np;
        Ok(())
    }

    pub async fn connect(self: &Arc<Self>) -> Result<(), String> {
        let client_id = self.settings.get().spotify_client_id.trim().to_string();
        if client_id.is_empty() {
            return Err("Spotify Client ID is required".into());
        }
        let verifier = pkce_verifier();
        let challenge = pkce_challenge(&verifier);
        let state = hex::encode(rand::random::<[u8; 16]>());
        let redirect = format!("http://{REDIRECT_HOST}:{REDIRECT_PORT}{REDIRECT_PATH}");
        let auth_url = format!(
            "https://accounts.spotify.com/authorize?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&code_challenge_method=S256&code_challenge={}",
            urlencoding::encode(&client_id),
            urlencoding::encode(&redirect),
            urlencoding::encode(SCOPES),
            urlencoding::encode(&state),
            urlencoding::encode(&challenge),
        );

        let (tx, rx) = oneshot::channel();
        *self.oauth_rx.lock().await = Some(tx);
        start_callback_server(self.clone(), state, verifier, client_id).await?;

        self.app
            .opener()
            .open_url(auth_url, None::<&str>)
            .map_err(|e| e.to_string())?;

        rx.await.map_err(|_| "auth cancelled".to_string())??;
        *self.connected.write() = true;
        let _ = self.poll_once().await;
        Ok(())
    }

    pub fn disconnect(&self) -> Result<(), String> {
        secrets::delete_secret(&token_path(&self.app)).map_err(|e| e.to_string())?;
        *self.connected.write() = false;
        *self.snapshot.write() = NowPlaying::default();
        Ok(())
    }
}

impl MediaProvider for Arc<SpotifyConnector> {
    fn id(&self) -> MediaSource {
        MediaSource::Spotify
    }

    fn snapshot(&self) -> NowPlaying {
        self.snapshot.read().clone()
    }

    fn play_pause(&self) {
        let playing = self.snapshot.read().is_playing;
        let path = if playing {
            "/me/player/pause"
        } else {
            "/me/player/play"
        };
        let this = Arc::clone(self);
        let path = path.to_string();
        runtime::spawn(async move {
            let _ = this.transport("PUT", &path).await;
        });
    }

    fn next(&self) {
        let this = Arc::clone(self);
        runtime::spawn(async move {
            let _ = this.transport("POST", "/me/player/next").await;
        });
    }

    fn previous(&self) {
        let this = Arc::clone(self);
        runtime::spawn(async move {
            let _ = this.transport("POST", "/me/player/previous").await;
        });
    }
}

impl SpotifyConnector {
    async fn transport(&self, method: &str, path: &str) -> Result<(), String> {
        let mut tokens = load_tokens(&self.app)?;
        if now_ms() + 30_000 >= tokens.expires_at_ms {
            tokens = refresh_tokens(self, &tokens).await?;
        }
        let url = format!("https://api.spotify.com/v1{path}");
        let req = match method {
            "PUT" => self.client.put(url),
            "POST" => self.client.post(url),
            _ => return Err("bad method".into()),
        };
        req.bearer_auth(&tokens.access_token)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn token_path(app: &AppHandle) -> std::path::PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_default()
        .join("secrets")
        .join("spotify.tokens.bin")
}

fn load_tokens(app: &AppHandle) -> Result<SpotifyTokens, String> {
    secrets::load_secret(&token_path(app))
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "not connected".into())
}

async fn refresh_tokens(
    conn: &SpotifyConnector,
    tokens: &SpotifyTokens,
) -> Result<SpotifyTokens, String> {
    let client_id = conn.settings.get().spotify_client_id.trim().to_string();
    let resp = conn
        .client
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", tokens.refresh_token.as_str()),
            ("client_id", client_id.as_str()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("refresh failed {}", resp.status()));
    }
    let body: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;
    let next = SpotifyTokens {
        access_token: body.access_token,
        refresh_token: body
            .refresh_token
            .unwrap_or_else(|| tokens.refresh_token.clone()),
        expires_at_ms: now_ms() + body.expires_in * 1000,
    };
    secrets::save_secret(&token_path(&conn.app), &next).map_err(|e| e.to_string())?;
    Ok(next)
}

async fn start_callback_server(
    conn: Arc<SpotifyConnector>,
    expected_state: String,
    verifier: String,
    client_id: String,
) -> Result<(), String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind((REDIRECT_HOST, REDIRECT_PORT))
        .await
        .map_err(|e| format!("callback bind: {e}"))?;
    runtime::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            let mut buf = vec![0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let mut code = None;
            let mut state = None;
            if let Some(line) = req.lines().next() {
                if let Some(path) = line.split_whitespace().nth(1) {
                    if let Some(q) = path.split('?').nth(1) {
                        for pair in q.split('&') {
                            if let Some((k, v)) = pair.split_once('=') {
                                let v = urlencoding::decode(v).unwrap_or_default();
                                match k {
                                    "code" => code = Some(v.into_owned()),
                                    "state" => state = Some(v.into_owned()),
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
            let body = if code.is_some() && state.as_deref() == Some(expected_state.as_str()) {
                if let Some(code) = code {
                    match exchange_code(&conn, &client_id, &code, &verifier).await {
                        Ok(()) => {
                            if let Some(tx) = conn.oauth_rx.lock().await.take() {
                                let _ = tx.send(Ok(()));
                            }
                            "Athena: Spotify connected. You can close this tab."
                        }
                        Err(e) => {
                            if let Some(tx) = conn.oauth_rx.lock().await.take() {
                                let _ = tx.send(Err(e.clone()));
                            }
                            &format!("Athena Spotify error: {e}")
                        }
                    }
                } else {
                    "Missing code"
                }
            } else {
                if let Some(tx) = conn.oauth_rx.lock().await.take() {
                    let _ = tx.send(Err("invalid state".into()));
                }
                "Invalid OAuth state"
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\nContent-Length: {}\r\n\r\n<html><body><p>{}</p></body></html>",
                body.len(),
                body
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    Ok(())
}

async fn exchange_code(
    conn: &SpotifyConnector,
    client_id: &str,
    code: &str,
    verifier: &str,
) -> Result<(), String> {
    let redirect = format!("http://{REDIRECT_HOST}:{REDIRECT_PORT}{REDIRECT_PATH}");
    let resp = conn
        .client
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect.as_str()),
            ("client_id", client_id),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("token exchange {}", resp.status()));
    }
    let body: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;
    let tokens = SpotifyTokens {
        access_token: body.access_token,
        refresh_token: body.refresh_token.ok_or("no refresh token")?,
        expires_at_ms: now_ms() + body.expires_in * 1000,
    };
    secrets::save_secret(&token_path(&conn.app), &tokens).map_err(|e| e.to_string())?;
    Ok(())
}

fn pkce_verifier() -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut rng = rand::thread_rng();
    (0..64)
        .map(|_| {
            let i = rng.gen_range(0..CHARSET.len());
            CHARSET[i] as char
        })
        .collect()
}

fn pkce_challenge(verifier: &str) -> String {
    let hash = Sha256::digest(verifier.as_bytes());
    base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        hash,
    )
}

async fn map_player(conn: &SpotifyConnector, body: &SpotifyPlayer) -> Result<NowPlaying, String> {
    let item = body
        .item
        .as_ref()
        .ok_or_else(|| "no item".to_string())?;
    let title = item.name.clone();
    let artist = item
        .artists
        .first()
        .map(|a| a.name.clone())
        .unwrap_or_default();
    let album = item.album.name.clone();
    let duration_ms = item.duration_ms as u64;
    let position_ms = body.progress_ms.unwrap_or(0) as u64;
    let is_playing = body.is_playing.unwrap_or(false);
    let track_id = item.uri.clone();

    let mut np = NowPlaying {
        source: MediaSource::Spotify,
        track_id: Some(track_id),
        title: Some(title.clone()),
        artist: Some(artist.clone()),
        album: Some(album.clone()),
        duration_ms: Some(duration_ms),
        position_ms: Some(position_ms),
        is_playing,
        updated_at: now_ms(),
        can_play_pause: true,
        can_skip_next: true,
        can_skip_previous: true,
        ..Default::default()
    };

    if let Some(url) = item
        .album
        .images
        .first()
        .map(|i| i.url.clone())
    {
        np.artwork_url = Some(url.clone());
        if let Ok(resp) = conn.client.get(&url).send().await {
            if let Ok(bytes) = resp.bytes().await {
            let sig = signature(&[&title, &artist, &album]);
            if let Ok(path) = artwork::write_cached(&conn.app, &sig, &bytes) {
                np.artwork_path = Some(path.to_string_lossy().into_owned());
                if let Some(hex) = color::accent_from_image_bytes(&bytes) {
                    np.accent_color = Some(hex);
                }
            }
            }
        }
    }
    Ok(np)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: u64,
}

#[derive(Debug, Deserialize)]
struct SpotifyPlayer {
    is_playing: Option<bool>,
    progress_ms: Option<i64>,
    item: Option<SpotifyTrack>,
}

#[derive(Debug, Deserialize)]
struct SpotifyTrack {
    name: String,
    uri: String,
    duration_ms: i64,
    artists: Vec<SpotifyArtist>,
    album: SpotifyAlbum,
}

#[derive(Debug, Deserialize)]
struct SpotifyArtist {
    name: String,
}

#[derive(Debug, Deserialize)]
struct SpotifyAlbum {
    name: String,
    images: Vec<SpotifyImage>,
}

#[derive(Debug, Deserialize)]
struct SpotifyImage {
    url: String,
}