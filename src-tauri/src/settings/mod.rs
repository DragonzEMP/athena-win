use std::fs;
use std::path::PathBuf;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayerMode {
    Compact,
    Visualizer,
    Lyrics,
}

impl Default for PlayerMode {
    fn default() -> Self {
        Self::Compact
    }
}

/// Which display to use for overlay placement and single-monitor screensaver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MonitorTarget {
    Primary,
    Cursor,
    Secondary,
    All,
}

impl Default for MonitorTarget {
    fn default() -> Self {
        Self::Primary
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub overlay_enabled: bool,
    pub glow_intensity: f32,
    pub glow_color: String,
    pub glow_thickness: f32,
    pub glow_blur: f32,
    pub glow_reactivity: f32,
    pub auto_color_from_artwork: bool,
    #[serde(default)]
    pub glow_rgb: bool,
    pub clock_24h: bool,
    pub start_overlay_on_launch: bool,
    pub player_mode: PlayerMode,
    #[serde(default)]
    pub monitor_target: MonitorTarget,
    #[serde(default)]
    pub spotify_client_id: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            overlay_enabled: true,
            glow_intensity: 0.75,
            glow_color: "#22d3ee".to_string(),
            glow_thickness: 0.5,
            glow_blur: 0.5,
            glow_reactivity: 0.7,
            auto_color_from_artwork: true,
            glow_rgb: false,
            clock_24h: true,
            start_overlay_on_launch: true,
            player_mode: PlayerMode::default(),
            monitor_target: MonitorTarget::default(),
            spotify_client_id: String::new(),
        }
    }
}

/// Partial update from the frontend (all fields optional).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub overlay_enabled: Option<bool>,
    pub glow_intensity: Option<f32>,
    pub glow_color: Option<String>,
    pub glow_thickness: Option<f32>,
    pub glow_blur: Option<f32>,
    pub glow_reactivity: Option<f32>,
    pub auto_color_from_artwork: Option<bool>,
    pub glow_rgb: Option<bool>,
    pub clock_24h: Option<bool>,
    pub start_overlay_on_launch: Option<bool>,
    pub player_mode: Option<PlayerMode>,
    pub monitor_target: Option<MonitorTarget>,
    pub spotify_client_id: Option<String>,
}

#[derive(Error, Debug)]
pub enum SettingsError {
    #[error("failed to resolve app data directory")]
    NoDataDir,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

pub struct SettingsStore {
    path: PathBuf,
    inner: RwLock<Settings>,
}

impl SettingsStore {
    pub fn load(app: &AppHandle) -> Result<Self, SettingsError> {
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|_| SettingsError::NoDataDir)?;
        fs::create_dir_all(&dir)?;
        let path = dir.join("settings.json");
        let settings = if path.exists() {
            let raw = fs::read_to_string(&path)?;
            serde_json::from_str(&raw).unwrap_or_default()
        } else {
            Settings::default()
        };
        let store = Self {
            path,
            inner: RwLock::new(settings),
        };
        store.save()?;
        Ok(store)
    }

    pub fn get(&self) -> Settings {
        self.inner.read().clone()
    }

    pub fn update(
        &self,
        app: &AppHandle,
        patch: SettingsPatch,
    ) -> Result<Settings, SettingsError> {
        {
            let mut guard = self.inner.write();
            if let Some(v) = patch.overlay_enabled {
                guard.overlay_enabled = v;
            }
            if let Some(v) = patch.glow_intensity {
                guard.glow_intensity = v.clamp(0.0, 1.0);
            }
            if let Some(v) = patch.glow_color {
                guard.glow_color = v;
            }
            if let Some(v) = patch.glow_thickness {
                guard.glow_thickness = v.clamp(0.0, 1.0);
            }
            if let Some(v) = patch.glow_blur {
                guard.glow_blur = v.clamp(0.0, 1.0);
            }
            if let Some(v) = patch.glow_reactivity {
                guard.glow_reactivity = v.clamp(0.0, 1.0);
            }
            if let Some(v) = patch.auto_color_from_artwork {
                guard.auto_color_from_artwork = v;
            }
            if let Some(v) = patch.glow_rgb {
                guard.glow_rgb = v;
            }
            if let Some(v) = patch.player_mode {
                guard.player_mode = v;
            }
            if let Some(v) = patch.spotify_client_id {
                guard.spotify_client_id = v;
            }
            if let Some(v) = patch.clock_24h {
                guard.clock_24h = v;
            }
            if let Some(v) = patch.start_overlay_on_launch {
                guard.start_overlay_on_launch = v;
            }
            if let Some(v) = patch.monitor_target {
                guard.monitor_target = v;
            }
        }
        self.save()?;
        let settings = self.get();
        let _ = app.emit("settings-changed", &settings);
        if patch.monitor_target.is_some() {
            let _ = crate::windows::sync_overlay_monitor(app);
        }
        Ok(settings)
    }

    fn save(&self) -> Result<(), SettingsError> {
        let settings = self.inner.read();
        let tmp = self.path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(&*settings)?;
        fs::write(&tmp, json)?;
        fs::rename(tmp, &self.path)?;
        Ok(())
    }
}