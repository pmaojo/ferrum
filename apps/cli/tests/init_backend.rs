use ferrum_cli::commands::{init, Frontend};
use serial_test::serial;
use std::env;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

/// Scaffold a project into the current directory. `init` writes relative to the process CWD, so
/// the caller must have switched into `dir` first.
///
/// Returns the path of the generated backend manifest.
fn scaffold_project(dir: &Path) -> PathBuf {
    init(
        "demo".to_string(),
        false,
        false,
        ferrum_cli::commands::DbType::Postgres,
        false,
        false,
        false,
        Frontend::React,
        false,
        false,
        false,
    )
    .unwrap();

    dir.join("demo/backend/Cargo.toml")
}

/// A fresh project must type-check as scaffolded.
#[test]
#[serial]
fn init_backend_builds() {
    let dir = tempdir().unwrap();
    let cwd = env::current_dir().unwrap();
    env::set_current_dir(&dir).unwrap();

    let backend_toml = scaffold_project(dir.path());

    let status = std::process::Command::new("cargo")
        .arg("check")
        .arg("--manifest-path")
        .arg(&backend_toml)
        .status()
        .expect("failed to run cargo check");

    env::set_current_dir(&cwd).unwrap();

    assert!(status.success());
}
