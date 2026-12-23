#![cfg(unix)]
//! `ferrum check` against a stand-in for vord that prints a fixed scan.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn fake_vord(dir: &Path, gate: &str) {
    let issue = |rule: &str, line: usize| {
        format!(r#"{{"rule":"{rule}","severity":"major","file":"lib.rs","line":{line},"column":1,"message":"m"}}"#)
    };
    let scan = format!(
        r#"{{"issues":[{},{}],"hotspots":[],"quality_gate":{{"status":"{gate}","conditions":[]}}}}"#,
        issue("smells:unwrap-usage", 2),
        issue("smells:long-function", 1),
    );
    let bin = dir.join("vord");
    fs::write(&bin, format!("#!/bin/sh\necho '{scan}'\n")).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
}

fn check(project: &Path, path: &Path) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ferrum"))
        .args(["check", "--json"])
        .arg(project)
        .env("PATH", path)
        .output()
        .unwrap();
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    (out.status.success(), text(out.stdout), text(out.stderr))
}

#[test]
fn check_merges_both_reports_once() {
    let bin = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(
        project.path().join("lib.rs"),
        "pub fn n(s: &str) -> u8 {\n    s.parse().unwrap()\n}\n",
    )
    .unwrap();

    fake_vord(bin.path(), "PASSED");
    let (ok, stdout, stderr) = check(project.path(), bin.path());
    assert!(ok, "{stderr}");
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let rules: Vec<_> = report["findings"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap()).collect();
    assert_eq!(rules, ["smells:long-function", "ferrum:panicking-call"]);

    fake_vord(bin.path(), "FAILED");
    assert!(!check(project.path(), bin.path()).0);
}

#[test]
fn check_without_vord_says_how_to_get_it() {
    let empty = tempfile::tempdir().unwrap();
    let (ok, _, stderr) = check(empty.path(), empty.path());
    assert!(!ok);
    assert!(stderr.contains("vord is not on PATH"), "{stderr}");
}
