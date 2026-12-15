use std::fs;
use std::path::{Path, PathBuf};

use lopdf::Document;
use pdf_unlock::{UnlockError, default_output_path, unlock_pdf};
use tempfile::TempDir;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn unlocked_is_plain(name: &str, password: &str) {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out.pdf");
    unlock_pdf(&fixture(name), &out, password).unwrap();
    let document = Document::load(&out).unwrap();
    assert!(!document.is_encrypted(), "{name} still encrypted");
    assert_eq!(document.get_pages().len(), 1);
}

#[test]
fn default_output_path_adds_suffix() {
    assert_eq!(
        default_output_path(Path::new("/a/b.pdf")),
        Path::new("/a/b_unlocked.pdf")
    );
}

#[test]
fn unlocks_rc4_40() {
    unlocked_is_plain("rc4_40.pdf", "secret");
}
#[test]
fn unlocks_rc4_128() {
    unlocked_is_plain("rc4_128.pdf", "secret");
}
#[test]
fn unlocks_aes_128() {
    unlocked_is_plain("aes_128.pdf", "secret");
}
#[test]
fn unlocks_aes_256() {
    unlocked_is_plain("aes_256.pdf", "secret");
}
#[test]
fn unlocks_owner_only_with_empty_password() {
    unlocked_is_plain("owner_only.pdf", "");
}
#[test]
fn unlocks_unencrypted_pdf() {
    unlocked_is_plain("plain.pdf", "");
}

#[test]
fn wrong_password_is_reported() {
    let dir = TempDir::new().unwrap();
    let result = unlock_pdf(&fixture("aes_256.pdf"), &dir.path().join("o.pdf"), "nope");
    assert!(
        matches!(result, Err(UnlockError::WrongPassword(_))),
        "{result:?}"
    );
    assert!(!dir.path().join("o.pdf").exists());
}

#[test]
fn missing_input_is_reported() {
    let dir = TempDir::new().unwrap();
    let result = unlock_pdf(&dir.path().join("nope.pdf"), &dir.path().join("o.pdf"), "");
    assert!(matches!(result, Err(UnlockError::InputNotFound(_))));
}

#[test]
fn refuses_to_overwrite_existing_output() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("o.pdf");
    fs::write(&out, "keep me").unwrap();
    assert!(unlock_pdf(&fixture("aes_128.pdf"), &out, "secret").is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "keep me");
}

#[cfg(unix)]
#[test]
fn output_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("o.pdf");
    unlock_pdf(&fixture("aes_128.pdf"), &out, "secret").unwrap();
    assert_eq!(fs::metadata(&out).unwrap().permissions().mode() & 0o077, 0);
}

#[test]
fn corrupt_pdf_gives_processing_error() {
    let dir = TempDir::new().unwrap();
    let bad = dir.path().join("bad.pdf");
    fs::write(&bad, b"not a pdf").unwrap();
    let result = unlock_pdf(&bad, &dir.path().join("o.pdf"), "");
    assert!(matches!(result, Err(UnlockError::Processing { .. })));
}
