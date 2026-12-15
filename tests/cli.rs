use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

fn copy_fixture(dir: &TempDir, name: &str) -> PathBuf {
    let from = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let to = dir.path().join(name);
    fs::copy(from, &to).unwrap();
    to
}

fn cli() -> Command {
    let mut command = Command::cargo_bin("pdf-unlock").unwrap();
    command.env_remove("PDF_PASSWORD");
    command
}

#[test]
fn success_writes_default_output() {
    let dir = TempDir::new().unwrap();
    let src = copy_fixture(&dir, "aes_256.pdf");
    cli().arg(&src).args(["-p", "secret"]).assert().code(0);
    assert!(dir.path().join("aes_256_unlocked.pdf").exists());
}

#[test]
fn password_from_environment() {
    let dir = TempDir::new().unwrap();
    let src = copy_fixture(&dir, "rc4_128.pdf");
    cli()
        .arg(&src)
        .env("PDF_PASSWORD", "secret")
        .assert()
        .code(0);
}

#[test]
fn wrong_password_exits_1() {
    let dir = TempDir::new().unwrap();
    let src = copy_fixture(&dir, "aes_128.pdf");
    cli().arg(&src).args(["-p", "bad"]).assert().code(1);
}

#[test]
fn same_input_and_output_exits_2() {
    let dir = TempDir::new().unwrap();
    let src = copy_fixture(&dir, "aes_128.pdf");
    cli()
        .arg(&src)
        .args(["-p", "secret", "-o"])
        .arg(&src)
        .assert()
        .code(2);
}

#[test]
fn existing_output_needs_force() {
    let dir = TempDir::new().unwrap();
    let src = copy_fixture(&dir, "aes_128.pdf");
    let out = dir.path().join("o.pdf");
    fs::write(&out, "keep me").unwrap();
    cli()
        .arg(&src)
        .args(["-p", "secret", "-o"])
        .arg(&out)
        .assert()
        .code(1);
    assert_eq!(fs::read_to_string(&out).unwrap(), "keep me");
    cli()
        .arg(&src)
        .args(["-p", "secret", "-f", "-o"])
        .arg(&out)
        .assert()
        .code(0);
}
