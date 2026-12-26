mod audio;
mod commands;
mod lyrics;
mod media;
mod settings;
mod windows;

use std::sync::Arc;

use lyrics::NullLyricsProvider;
use media::NullMediaProvider;
use settings::SettingsStore;
use tauri::{Manager, WindowEvent};

pub struct AppState {
    pub settings: SettingsStore,
    pub audio: Arc<audio::AudioEngine>,
    pub _media: NullMediaProvider,
    pub _lyrics: NullLyricsProvider,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::focus_main_public(app);
        }));
    }

    builder
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let settings_store = SettingsStore::load(app.handle())?;
            let settings = settings_store.get();
            windows::setup_secondary_windows(app, &settings)?;
            let audio = audio::AudioEngine::start(app.handle().clone());
            app.manage(AppState {
                settings: settings_store,
                audio,
                _media: NullMediaProvider,
                _lyrics: NullLyricsProvider,
            });
            windows::setup_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::set_settings,
            commands::audio_status,
            commands::subscribe_audio_frames,
            commands::set_overlay_enabled,
            commands::open_screensaver,
            commands::close_screensaver,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
