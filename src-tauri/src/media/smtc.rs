use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::RwLock;
use tauri::AppHandle;

use super::{MediaProvider, MediaSource, NowPlaying};
use crate::media::artwork::{self, signature};
use crate::media::color;

pub enum SmtcCommand {
    PlayPause,
    Next,
    Previous,
}

pub struct SmtcProvider {
    inner: Arc<RwLock<NowPlaying>>,
    alive: Arc<RwLock<bool>>,
    cmd_tx: Sender<SmtcCommand>,
}

impl SmtcProvider {
    pub fn start(app: AppHandle) -> Self {
        let inner = Arc::new(RwLock::new(NowPlaying::default()));
        let alive = Arc::new(RwLock::new(true));
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let inner_bg = inner.clone();
        let alive_bg = alive.clone();
        thread::Builder::new()
            .name("athena-smtc".into())
            .spawn(move || smtc_thread(app, inner_bg, alive_bg, cmd_rx))
            .expect("smtc thread");
        Self {
            inner,
            alive,
            cmd_tx,
        }
    }
}

impl Drop for SmtcProvider {
    fn drop(&mut self) {
        *self.alive.write() = false;
    }
}

impl MediaProvider for SmtcProvider {
    fn id(&self) -> MediaSource {
        MediaSource::System
    }

    fn snapshot(&self) -> NowPlaying {
        self.inner.read().clone()
    }

    fn play_pause(&self) {
        let _ = self.cmd_tx.send(SmtcCommand::PlayPause);
    }

    fn next(&self) {
        let _ = self.cmd_tx.send(SmtcCommand::Next);
    }

    fn previous(&self) {
        let _ = self.cmd_tx.send(SmtcCommand::Previous);
    }
}

fn smtc_thread(
    app: AppHandle,
    out: Arc<RwLock<NowPlaying>>,
    alive: Arc<RwLock<bool>>,
    cmd_rx: Receiver<SmtcCommand>,
) {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    let manager = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync() {
        Ok(op) => op.get().ok(),
        Err(_) => None,
    };

    let mut last_poll = Instant::now();
    while *alive.read() {
        while let Ok(cmd) = cmd_rx.try_recv() {
            if let Some(ref manager) = manager {
                if let Ok(session) = manager.GetCurrentSession() {
                    match cmd {
                        SmtcCommand::PlayPause => {
                            let _ = session.TryTogglePlayPauseAsync().and_then(|a| a.get());
                        }
                        SmtcCommand::Next => {
                            let _ = session.TrySkipNextAsync().and_then(|a| a.get());
                        }
                        SmtcCommand::Previous => {
                            let _ = session.TrySkipPreviousAsync().and_then(|a| a.get());
                        }
                    }
                }
            }
        }

        if last_poll.elapsed() >= Duration::from_secs(1) {
            last_poll = Instant::now();
            if let Some(ref manager) = manager {
                if let Ok(session) = manager.GetCurrentSession() {
                    let prev = out.read().clone();
                    if let Some(np) = read_session(&app, &session, &prev) {
                        *out.write() = np;
                    } else if prev.title.is_some() {
                        // Keep last metadata if a transient read fails mid-playback.
                        *out.write() = prev;
                    } else {
                        *out.write() = NowPlaying::default();
                    }
                } else if out.read().title.is_none() {
                    *out.write() = NowPlaying::default();
                }
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn read_session(
    app: &AppHandle,
    session: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
    prev: &NowPlaying,
) -> Option<NowPlaying> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus;

    let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
    let raw_title = props.Title().ok()?.to_string();
    if raw_title.trim().is_empty() {
        return None;
    }
    let raw_artist = props
        .Artist()
        .ok()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let (title, artist) =
        crate::lyrics::normalize::normalize_lookup(&raw_title, &raw_artist);
    let title = if title.is_empty() {
        raw_title.clone()
    } else {
        title
    };
    let artist = if artist.is_empty() {
        raw_artist
    } else {
        artist
    };
    let album = props
        .AlbumTitle()
        .ok()
        .map(|s| s.to_string())
        .unwrap_or_default();

    let playback = session.GetPlaybackInfo().ok()?;
    let status = playback.PlaybackStatus().ok()?;
    let is_playing = matches!(
        status,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
            | GlobalSystemMediaTransportControlsSessionPlaybackStatus::Changing
    );

    let (position_ms, duration_ms, position_updated_at) =
        if let Ok(timeline) = session.GetTimelineProperties() {
            let start_ns = timeline
                .StartTime()
                .ok()
                .map(|t| t.Duration)
                .unwrap_or(0);
            let pos_ns = timeline
                .Position()
                .ok()
                .map(|t| t.Duration)
                .unwrap_or(start_ns);
            let end_ns = timeline
                .EndTime()
                .ok()
                .map(|t| t.Duration)
                .unwrap_or(start_ns);
            let base_ms = ((pos_ns - start_ns).max(0) / 10_000) as u64;
            let dur = ((end_ns - start_ns).max(0) / 10_000) as u64;
            let last_updated_ms = timeline
                .LastUpdatedTime()
                .ok()
                .map(|d| winrt_time_to_unix_ms(d.UniversalTime))
                .unwrap_or(0);
            let anchor_at = if last_updated_ms > 0 {
                last_updated_ms
            } else {
                now_ms()
            };
            (
                Some(base_ms),
                if dur > 0 { Some(dur) } else { None },
                Some((base_ms, anchor_at)),
            )
        } else {
            (
                prev.position_ms,
                prev.duration_ms,
                None,
            )
        };

    let controls = playback.Controls().ok()?;
    let can_play_pause = controls.IsPlayEnabled().ok().unwrap_or(false)
        || controls.IsPauseEnabled().ok().unwrap_or(false);
    let can_next = controls.IsNextEnabled().ok().unwrap_or(false);
    let can_prev = controls.IsPreviousEnabled().ok().unwrap_or(false);

    let source_id = session
        .SourceAppUserModelId()
        .ok()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let source = map_source(&source_id);

    let track_id = format!("{source_id}|{title}|{artist}");
    let same_track = prev.track_id.as_deref() == Some(track_id.as_str());
    let (final_position_ms, final_updated_at) = resolve_position_anchor(
        prev,
        &track_id,
        is_playing,
        position_ms,
        position_updated_at,
    );
    let mut np = NowPlaying {
        source,
        track_id: Some(track_id.clone()),
        title: Some(title.clone()),
        artist: if artist.trim().is_empty() {
            None
        } else {
            Some(artist.clone())
        },
        album: if album.trim().is_empty() {
            None
        } else {
            Some(album.clone())
        },
        duration_ms,
        position_ms: final_position_ms,
        is_playing,
        updated_at: final_updated_at,
        can_play_pause,
        can_skip_next: can_next,
        can_skip_previous: can_prev,
        artwork_path: if same_track {
            prev.artwork_path.clone()
        } else {
            None
        },
        artwork_url: if same_track {
            prev.artwork_url.clone()
        } else {
            None
        },
        accent_color: if same_track {
            prev.accent_color.clone()
        } else {
            None
        },
        ..Default::default()
    };

    if let Ok(thumb) = props.Thumbnail() {
        if let Ok(stream) = thumb.OpenReadAsync().and_then(|a| a.get()) {
            if let Ok(bytes) = read_stream(&stream) {
                if !bytes.is_empty() {
                    let payload = artwork::normalize_image_bytes(&bytes).unwrap_or_else(|| bytes.clone());
                    let sig = signature(&[&title, &artist, &album]);
                    if let Ok(path) = artwork::write_cached(app, &sig, &payload) {
                        np.artwork_path = Some(path.to_string_lossy().into_owned());
                        if let Some(hex) = color::accent_from_image_bytes(&payload) {
                            np.accent_color = Some(hex);
                        }
                    }
                }
            }
        }
    }

    Some(np)
}

fn map_source(app_id: &str) -> MediaSource {
    let id = app_id.to_ascii_lowercase();
    if id.contains("spotify") {
        MediaSource::Spotify
    } else if id.contains("youtubemusic") || id.contains("ytmusic") {
        MediaSource::Ytmusic
    } else if id.contains("chrome") || id.contains("msedge") || id.contains("youtube") {
        MediaSource::Youtube
    } else {
        MediaSource::System
    }
}

fn read_stream(
    stream: &windows::Storage::Streams::IRandomAccessStreamWithContentType,
) -> Result<Vec<u8>, windows::core::Error> {
    use windows::Storage::Streams::DataReader;

    let size = stream.Size()?;
    if size == 0 || size > 8 * 1024 * 1024 {
        return Ok(Vec::new());
    }

    let _ = stream.Seek(0)?;
    let input = stream.GetInputStreamAt(0)?;
    let reader = DataReader::CreateDataReader(&input)?;
    let loaded = reader.LoadAsync(size as u32)?.get()?;
    let len = loaded.min(size as u32) as usize;
    let mut buffer = vec![0u8; len];
    reader.ReadBytes(&mut buffer)?;
    Ok(buffer)
}

fn winrt_time_to_unix_ms(universal_time: i64) -> u64 {
    const UNIX_EPOCH_FILETIME: u64 = 116_444_736_000_000_000;
    let ticks = universal_time.max(0) as u64;
    if ticks < UNIX_EPOCH_FILETIME {
        return 0;
    }
    (ticks - UNIX_EPOCH_FILETIME) / 10_000
}

/// Chrome often reports a frozen `Position` with a fresh wall clock each poll. Keep the
/// previous anchor when the raw SMTC base position did not move while still playing.
fn resolve_position_anchor(
    prev: &NowPlaying,
    track_id: &str,
    is_playing: bool,
    reported_base_ms: Option<u64>,
    raw: Option<(u64, u64)>,
) -> (Option<u64>, u64) {
    let Some(reported_base_ms) = reported_base_ms else {
        return (prev.position_ms, prev.updated_at);
    };
    let Some((base_ms, anchor_at)) = raw else {
        return (Some(reported_base_ms), now_ms());
    };

    let same_track = prev.track_id.as_deref() == Some(track_id);
    if same_track && is_playing && prev.is_playing {
        if let Some(prev_base) = prev.position_ms {
            if base_ms == prev_base && anchor_at == prev.updated_at {
                return (prev.position_ms, prev.updated_at);
            }
        }
    }

    if !is_playing {
        return (Some(base_ms), anchor_at);
    }

    (Some(base_ms), anchor_at)
}

pub fn interpolated_ms(np: &NowPlaying) -> u64 {
    let base = np.position_ms.unwrap_or(0);
    if !np.is_playing {
        return base;
    }
    let elapsed = now_ms().saturating_sub(np.updated_at);
    let dur = np.duration_ms.unwrap_or(u64::MAX);
    (base + elapsed).min(dur)
}

pub fn now_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}