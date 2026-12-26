use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use thiserror::Error;

use super::normalize::normalize_lookup;
use super::LyricTimeline;

#[derive(Error, Debug)]
pub enum CacheError {
    #[error("no app data")]
    NoDataDir,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn cache_dir(app: &AppHandle) -> Result<PathBuf, CacheError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|_| CacheError::NoDataDir)?
        .join("lyrics");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Cache key from raw SMTC metadata (normalized for LRCLIB before hashing).
pub fn cache_key_raw(
    raw_title: &str,
    raw_artist: &str,
    duration_s: Option<u64>,
) -> String {
    let (track_name, artist_name) = normalize_lookup(raw_title, raw_artist);
    cache_key_normalized(&track_name, &artist_name, duration_s)
}

/// Key for normalized track/artist strings (same song across different YouTube uploads).
pub fn cache_key_normalized(
    track_name: &str,
    artist_name: &str,
    duration_s: Option<u64>,
) -> String {
    let dur = duration_s.map(|d| d.to_string()).unwrap_or_default();
    let joined = format!("{artist_name}|{track_name}|{dur}");
    hex::encode(Sha256::digest(joined.as_bytes()))
}

pub fn load_cached(app: &AppHandle, key: &str) -> Result<Option<LyricTimeline>, CacheError> {
    let path = cache_dir(app)?.join(format!("{key}.json"));
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path)?;
    let timeline: LyricTimeline = serde_json::from_str(&raw)?;
    if timeline.lines.is_empty() {
        let _ = fs::remove_file(path);
        return Ok(None);
    }
    Ok(Some(timeline))
}

pub fn save_cached(app: &AppHandle, key: &str, timeline: &LyricTimeline) -> Result<(), CacheError> {
    if timeline.lines.is_empty() {
        return Ok(());
    }
    let path = cache_dir(app)?.join(format!("{key}.json"));
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string(timeline)?;
    fs::write(&tmp, json)?;
    fs::rename(tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_youtube_metadata_maps_to_same_key() {
        let dur = Some(248_u64);
        let a = cache_key_raw("Eminem - Not Afraid", "EminemVEVO", dur);
        let b = cache_key_raw("Not Afraid", "Eminem", dur);
        assert_eq!(a, b);
    }

    #[test]
    fn different_duration_yields_different_key() {
        let a = cache_key_raw("Not Afraid", "Eminem", Some(248));
        let b = cache_key_raw("Not Afraid", "Eminem", Some(300));
        assert_ne!(a, b);
    }
}