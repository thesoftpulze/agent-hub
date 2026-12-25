use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Error, Result};

pub fn create_dir_all(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(Error::io(path))
}

/// Creates the folder if needed and keeps other users of this machine out of it. A folder
/// that belongs to someone else is used as it is.
pub fn create_private_dir(path: &Path) -> Result<()> {
    create_dir_all(path)?;
    let mode = path.metadata().map_err(Error::io(path))?.permissions();
    if mode.mode() & 0o077 == 0 {
        return Ok(());
    }
    match fs::set_permissions(path, fs::Permissions::from_mode(0o700)) {
        Err(error) if error.kind() != ErrorKind::PermissionDenied => Err(Error::io(path)(error)),
        _ => Ok(()),
    }
}

pub fn read_yaml<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).map_err(Error::io(path))?;
    serde_saphyr::from_str(&text).map_err(|e| Error::invalid_file(path, e))
}

pub fn write_yaml(path: &Path, value: &impl Serialize) -> Result<()> {
    let text = serde_saphyr::to_string(value).map_err(|e| Error::invalid_file(path, e))?;
    write_if_changed(path, &text)
}

/// Replaces the file atomically, so a concurrent reader never sees a partial write.
pub fn write_if_changed(path: &Path, text: &str) -> Result<()> {
    if fs::read_to_string(path).is_ok_and(|current| current == text) {
        return Ok(());
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, text).map_err(Error::io(&temp))?;
    fs::rename(&temp, path).map_err(Error::io(path))
}

pub fn ensure_symlink(target: &Path, link: &Path) -> Result<()> {
    if fs::read_link(link).is_ok_and(|current| current == target) {
        return Ok(());
    }
    if link.is_symlink() {
        fs::remove_file(link).map_err(Error::io(link))?;
    }
    match symlink(target, link) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists && link.is_symlink() => Ok(()),
        result => result.map_err(Error::io(link)),
    }
}
