use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ArtworkError {
    #[error("no app data dir")]
    NoDataDir,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub fn artwork_dir(app: &AppHandle) -> Result<PathBuf, ArtworkError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|_| ArtworkError::NoDataDir)?
        .join("artwork");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn signature(parts: &[&str]) -> String {
    let joined = parts.join("|");
    let hash = Sha256::digest(joined.as_bytes());
    hex::encode(&hash[..16])
}

pub fn cache_path(app: &AppHandle, sig: &str, ext: &str) -> Result<PathBuf, ArtworkError> {
    Ok(artwork_dir(app)?.join(format!("{sig}.{ext}")))
}

/// Decode with the image crate and re-encode as PNG when SMTC sends BMP/unknown bytes.
pub fn normalize_image_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.is_empty() {
        return None;
    }
    let img = image::load_from_memory(bytes).ok()?;
    let mut out = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut out);
    img.write_to(&mut cursor, image::ImageFormat::Png).ok()?;
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn write_cached(app: &AppHandle, sig: &str, bytes: &[u8]) -> Result<PathBuf, ArtworkError> {
    let ext = detect_ext(bytes);
    let path = cache_path(app, sig, ext)?;
    let tmp = path.with_extension(format!("{ext}.tmp"));
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, &path)?;
    Ok(path)
}

fn detect_ext(bytes: &[u8]) -> &'static str {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        "jpg"
    } else if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        "jpg"
    }
}