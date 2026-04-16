/**
@module KIMURA.SUBSTRATE.STATE
Resolves user-local authority state roots and secret artifacts so workflow code does not hand-roll XDG layout or secret-file conventions.
*/
// @fileimplements KIMURA.SUBSTRATE.STATE
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{KimuraError, Result};

pub const KIMURA_STATE_ROOT_ENV: &str = "KIMURA_STATE_ROOT";

pub fn kimura_state_root() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os(KIMURA_STATE_ROOT_ENV) {
        let path = PathBuf::from(path);
        if !path.as_os_str().is_empty() {
            return Ok(path);
        }
    }

    if let Some(path) = std::env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(path);
        if !path.as_os_str().is_empty() {
            return Ok(path.join("kimura"));
        }
    }

    let home = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            KimuraError::ConfigShape("unable to resolve HOME or XDG_STATE_HOME".to_string())
        })?;
    Ok(home.join(".local").join("state").join("kimura"))
}

pub fn recovery_key_path() -> Result<PathBuf> {
    Ok(kimura_state_root()?.join("recovery-key"))
}

pub fn repo_scoped_state_dir_under(state_root: &Path, repo_root: &Path, surface: &str) -> PathBuf {
    let canonical = normalized_path(repo_root);
    let key = hex::encode(Sha256::digest(canonical.display().to_string().as_bytes()));
    state_root.join(surface).join(key)
}

pub fn normalized_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

pub fn normalized_path_string(path: &Path) -> String {
    normalized_path(path).display().to_string()
}

pub fn ensure_parent_dir(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn read_or_create_secret(path: &Path, context: &str) -> Result<Vec<u8>> {
    if path.exists() {
        return fs::read(path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", path.display()),
            source,
        });
    }

    ensure_parent_dir(path)?;
    let secret = random_secret_bytes(32)?;
    fs::write(path, &secret).map_err(|source| KimuraError::Io {
        context: format!("writing {} for {context}", path.display()),
        source,
    })?;
    Ok(secret)
}

pub fn random_secret_bytes(len: usize) -> Result<Vec<u8>> {
    let mut file = fs::File::open("/dev/urandom").map_err(|source| KimuraError::Io {
        context: "opening /dev/urandom".to_string(),
        source,
    })?;
    let mut bytes = vec![0u8; len];
    file.read_exact(&mut bytes)
        .map_err(|source| KimuraError::Io {
            context: "reading /dev/urandom".to_string(),
            source,
        })?;
    Ok(bytes)
}
