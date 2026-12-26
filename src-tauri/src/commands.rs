use tauri::ipc::Channel;
use tauri::{AppHandle, State, Window};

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
