use tauri::ipc::Channel;
use tauri::{AppHandle, State, Window};

use crate::lyrics::LyricTimeline;
use crate::media::{MediaStatus, NowPlaying};
use crate::settings::{Settings, SettingsPatch};
use crate::windows;
use crate::AppState;

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings.get()
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<AppState>,
    patch: SettingsPatch,
) -> Result<Settings, String> {
    state
        .settings
        .update(&app, patch)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_status(state: State<AppState>) -> crate::audio::AudioStatus {
    state.audio.status()
}

#[tauri::command]
pub fn subscribe_audio_frames(
    window: Window,
    state: State<AppState>,
    on_frame: Channel,
) -> Result<(), String> {
    let label = window.label().to_string();
    state.audio.subscribe(label, on_frame);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_audio_frames(window: Window, state: State<AppState>) -> Result<(), String> {
    state.audio.unsubscribe(&window.label());
    Ok(())
}

#[tauri::command]
pub fn set_overlay_enabled(
    app: AppHandle,
    state: State<AppState>,
    enabled: bool,
) -> Result<Settings, String> {
    let settings = state
        .settings
        .update(
            &app,
            SettingsPatch {
                overlay_enabled: Some(enabled),
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
    windows::set_overlay_visible(&app, enabled).map_err(|e| e.to_string())?;
    Ok(settings)
}

#[tauri::command]
pub fn open_screensaver(app: AppHandle) -> Result<(), String> {
    windows::open_screensaver(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn close_screensaver(app: AppHandle) -> Result<(), String> {
    windows::close_screensaver(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_now_playing(state: State<AppState>) -> NowPlaying {
    state.media.now_playing()
}

#[tauri::command]
pub fn get_media_status(state: State<AppState>) -> MediaStatus {
    state.media.status()
}

#[tauri::command]
pub fn media_play_pause(state: State<AppState>) {
    state.media.play_pause();
}

#[tauri::command]
pub fn media_next(state: State<AppState>) {
    state.media.next();
}

#[tauri::command]
pub fn media_previous(state: State<AppState>) {
    state.media.previous();
}

#[tauri::command]
pub async fn spotify_connect(state: State<'_, AppState>) -> Result<(), String> {
    state.media.spotify_connect().await
}

#[tauri::command]
pub fn spotify_disconnect(state: State<AppState>) -> Result<(), String> {
    state.media.spotify_disconnect()
}

#[tauri::command]
pub async fn ytm_connect(state: State<'_, AppState>) -> Result<(), String> {
    state.media.ytm_connect().await
}

#[tauri::command]
pub fn ytm_disconnect(state: State<AppState>) -> Result<(), String> {
    state.media.ytm_disconnect()
}

#[tauri::command]
pub fn get_lyrics(state: State<AppState>) -> LyricTimeline {
    state.lyrics.timeline()
}