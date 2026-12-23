use std::fs;
use std::process::Command;

fn ferrum(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ferrum")).args(args).output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn holes_lists_pending_and_filled() {
    let dir = tempfile::tempdir().unwrap();
    let hole = ferrum_compiler::line_hole("", "job-a", "job", "job:a", "()");
    fs::write(dir.path().join("a.rs"), hole).unwrap();
    fs::write(dir.path().join("b.rs"), "// vord:hole job-b\nrun();\n// vord:end-hole\n").unwrap();
    let (ok, out) = ferrum(&["holes", dir.path().to_str().unwrap(), "--json"]);
    assert!(ok);
    let holes: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((&holes[0]["name"], &holes[0]["pending"]), (&"job-a".into(), &true.into()));
    assert_eq!((&holes[1]["name"], &holes[1]["pending"]), (&"job-b".into(), &false.into()));
    assert_eq!(holes[1]["line"], 2);
}

#[test]
fn audit_exit_status_follows_severity() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.rs");
    let path = file.to_str().unwrap();
    fs::write(&file, "fn f() { a.unwrap(); }").unwrap();
    let (ok, out) = ferrum(&["audit", path, "--json"]);
    assert!(ok);
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["findings"][0]["rule"], "panicking-call");
    assert!(!ferrum(&["audit", path, "--deny-warnings"]).0);
    fs::write(&file, "fn f() { unsafe { g() } }").unwrap();
    assert!(!ferrum(&["audit", path]).0);
}

#[test]
fn agents_keeps_existing_files_unless_forced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    fs::write(dir.path().join("AGENTS.md"), "mine").unwrap();
    let guide = || fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
    assert!(ferrum(&["agents", path]).0);
    assert_eq!(guide(), "mine");
    assert!(dir.path().join(".agents/skills/change-the-graph/references/dsl.md").exists());
    assert!(ferrum(&["agents", path, "--force"]).0);
    assert!(guide().contains("ferrum audit"));
}
