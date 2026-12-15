//! Remove the password from an encrypted PDF (the password must be known).

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use lopdf::Document;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UnlockError {
    #[error("input file not found: {0} (expected an existing .pdf)")]
    InputNotFound(PathBuf),
    #[error("wrong password for {0}")]
    WrongPassword(PathBuf),
    #[error("cannot process {path}: {reason}")]
    Processing { path: PathBuf, reason: String },
}

pub fn default_output_path(source: &Path) -> PathBuf {
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    let name = match source.extension() {
        Some(ext) => format!("{stem}_unlocked.{}", ext.to_string_lossy()),
        None => format!("{stem}_unlocked"),
    };
    source.with_file_name(name)
}

pub fn unlock_pdf(source: &Path, output: &Path, password: &str) -> Result<(), UnlockError> {
    if !source.is_file() {
        return Err(UnlockError::InputNotFound(source.to_path_buf()));
    }
    let mut document = load_decrypted(source, password)?;
    save_private(&mut document, output).map_err(|e| processing(source, e.to_string()))
}

fn load_decrypted(source: &Path, password: &str) -> Result<Document, UnlockError> {
    Document::load_with_password(source, password).map_err(|error| match error {
        lopdf::Error::InvalidPassword => UnlockError::WrongPassword(source.to_path_buf()),
        other => processing(source, other.to_string()),
    })
}

fn processing(source: &Path, reason: String) -> UnlockError {
    UnlockError::Processing {
        path: source.to_path_buf(),
        reason,
    }
}

/// Create the file owner-only and never follow or overwrite an existing one.
fn save_private(document: &mut Document, output: &Path) -> std::io::Result<()> {
    let mut file = create_owner_only(output)?;
    let written = document.save_to(&mut file).and_then(|()| file.flush());
    if written.is_err() {
        let _ = fs::remove_file(output);
    }
    written
}

#[cfg(unix)]
fn create_owner_only(output: &Path) -> std::io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(output)
}

#[cfg(not(unix))]
fn create_owner_only(output: &Path) -> std::io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(output)
}
