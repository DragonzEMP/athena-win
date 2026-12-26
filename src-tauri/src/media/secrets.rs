use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SecretError {
    #[error("no app data dir")]
    #[allow(dead_code)]
    NoDataDir,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("dpapi failed")]
    Dpapi,
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

#[allow(dead_code)]
pub fn secrets_dir(app: &AppHandle) -> Result<PathBuf, SecretError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|_| SecretError::NoDataDir)?
        .join("secrets");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at_ms: u64,
}

pub fn save_secret<T: Serialize>(path: &Path, value: &T) -> Result<(), SecretError> {
    let json = serde_json::to_vec(value)?;
    let encrypted = protect(&json)?;
    let tmp = path.with_extension("bin.tmp");
    fs::write(&tmp, encrypted)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn load_secret<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, SecretError> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read(path)?;
    let plain = unprotect(&raw)?;
    Ok(Some(serde_json::from_slice(&plain)?))
}

pub fn delete_secret(path: &Path) -> Result<(), SecretError> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn protect(data: &[u8]) -> Result<Vec<u8>, SecretError> {
    use windows::Win32::Security::Cryptography::{CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN};

    let mut plain = data.to_vec();
    use windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB;

    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &mut in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|_| SecretError::Dpapi)?;
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let out = slice.to_vec();
        let _ = windows::Win32::Foundation::LocalFree(Some(
            windows::Win32::Foundation::HLOCAL(out_blob.pbData as *mut core::ffi::c_void),
        ));
        Ok(out)
    }
}

fn unprotect(data: &[u8]) -> Result<Vec<u8>, SecretError> {
    use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN};

    let mut cipher = data.to_vec();
    use windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB;

    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &mut in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|_| SecretError::Dpapi)?;
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let out = slice.to_vec();
        let _ = windows::Win32::Foundation::LocalFree(Some(
            windows::Win32::Foundation::HLOCAL(out_blob.pbData as *mut core::ffi::c_void),
        ));
        Ok(out)
    }
}