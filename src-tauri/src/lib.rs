mod audio;
mod commands;
mod lyrics;
mod media;
mod settings;
mod windows;

use std::sync::Arc;

use lyrics::LyricsService;
use media::MediaHub;
use settings::SettingsStore;
use tauri::{Manager, WindowEvent};

pub struct AppState {
    _runtime: tokio::runtime::Runtime,
    pub settings: Arc<SettingsStore>,
    pub audio: Arc<audio::AudioEngine>,
    pub media: Arc<MediaHub>,
    pub lyrics: Arc<LyricsService>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
                windows::focus_main_public(app);
            }))
            .plugin(tauri_plugin_autostart::Builder::new().build());
    }

    builder
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("athena-media")
                .build()
                .expect("tokio runtime");
            media::runtime::init(runtime.handle().clone());
            let settings_store = Arc::new(SettingsStore::load(app.handle())?);
            let settings = settings_store.get();
            let audio = audio::AudioEngine::start(app.handle().clone());
            let lyrics = LyricsService::new(app.handle().clone());
            let media = MediaHub::start(
                app.handle().clone(),
                settings_store.clone(),
                lyrics.clone(),
            );
            app.manage(AppState {
                _runtime: runtime,
                settings: settings_store.clone(),
                audio,
                media,
                lyrics,
            });
            windows::ensure_main_visible(app.handle());
            windows::setup_secondary_windows(app, &settings)?;
            windows::setup_tray(app.handle())?;
            windows::finish_startup(app.handle(), &settings)?;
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
            commands::unsubscribe_audio_frames,
            commands::set_overlay_enabled,
            commands::open_screensaver,
            commands::close_screensaver,
            commands::get_now_playing,
            commands::get_media_status,
            commands::media_play_pause,
            commands::media_next,
            commands::media_previous,
            commands::spotify_connect,
            commands::spotify_disconnect,
            commands::ytm_connect,
            commands::ytm_disconnect,
            commands::get_lyrics,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}