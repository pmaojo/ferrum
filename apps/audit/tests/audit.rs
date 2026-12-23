use ferrum_audit::{audit, Effect, Report, Rule};
use std::fs;

/// Audit a crate made of `(path, content)` files.
fn run(files: &[(&str, &str)]) -> Report {
    let dir = tempfile::tempdir().unwrap();
    for (path, content) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    audit(dir.path()).unwrap()
}

/// `(line, rule)` of every finding in a single source file.
fn rules(source: &str) -> Vec<(usize, Rule)> {
    run(&[("src/lib.rs", source)]).findings.iter().map(|f| (f.line, f.rule)).collect()
}

#[test]
fn unsafe_needs_a_safety_comment() {
    assert_eq!(
        rules("fn f(p: *const u8) -> u8 {\n    unsafe { *p }\n}\nunsafe fn g() {}\nunsafe impl Send for S {}\n"),
        [(2, Rule::UnsafeWithoutSafety), (4, Rule::UnsafeWithoutSafety), (5, Rule::UnsafeWithoutSafety)]
    );
    let documented = "fn f(p: *const u8) -> u8 {
    // SAFETY: callers pass a valid pointer,
    // checked above.
    let v =
        unsafe { *p };
    v + unsafe {
        // SAFETY: as above.
        *p
    }
}
/// # Safety
/// `p` must be valid.
#[inline]
pub unsafe fn g(p: *const u8) {}
";
    assert_eq!(rules(documented), []);
}

#[test]
fn guards_must_not_cross_an_await() {
    let held = "async fn f(m: &Mutex<u8>) {\n    let g = m.lock().unwrap();\n    if true {\n        x().await;\n    }\n}\n";
    assert_eq!(rules(held), [(4, Rule::GuardAcrossAwait)]);
    for fine in [
        "async fn f() { let g = m.lock().unwrap(); drop(g); x().await; }",
        "async fn f() { { let g = m.lock().unwrap(); } x().await; }",
        "async fn f() { let g = m.lock().await; x().await; }",
        "async fn f() { let g = m.lock().unwrap(); spawn(async move { x().await }); }",
        "async fn f() { let v = m.lock().unwrap().clone(); x().await; }",
    ] {
        assert_eq!(rules(fine), [], "{fine}");
    }
}

#[test]
fn blocking_calls_are_reported_only_in_async_code() {
    let source = "use std::fs as files;
use std::{thread::{self, sleep}};
async fn f() {
    files::read(p);
    sleep(d);
    thread::sleep(d);
    spawn_blocking(|| files::read(p));
    tokio::fs::read(p).await;
}
fn g() { files::read(p); async { files::read(p) }; }
";
    assert_eq!(
        rules(source),
        [
            (4, Rule::BlockingInAsync),
            (5, Rule::BlockingInAsync),
            (6, Rule::BlockingInAsync),
            (10, Rule::BlockingInAsync)
        ]
    );
}

#[test]
fn panics_are_reported_outside_tests() {
    let source = "fn f() { a.unwrap(); m.lock().unwrap(); p.expect(x, y); println!(\"{}\", b.expect(\"b\")); }
fn g() { todo!() }
#[test]
fn t() { a.unwrap(); todo!() }
#[cfg(test)]
mod tests { fn h() { a.unwrap(); } }
";
    assert_eq!(rules(source), [(1, Rule::PanickingCall), (1, Rule::PanickingCall), (2, Rule::Unfinished)]);
    let report = run(&[("Cargo.toml", ""), ("tests/t.rs", "fn helper() { a.unwrap(); }")]);
    assert_eq!(report.findings, []);
}

#[test]
fn signatures_that_invite_mistakes() {
    let source = "fn a(user_id: u64, post_id: u64) {}
fn b(user_id: UserId, post_id: PostId) {}
fn c(user_id: u64, name: &str) {}
fn d(x: bool, y: bool, z: bool) {}
fn e(from_id: &str, to_id: String) {}
";
    assert_eq!(rules(source), [(1, Rule::SwappableIds), (4, Rule::BoolParams)]);
}

#[test]
fn allow_needs_a_known_rule_and_a_reason() {
    let source = "fn f() {
    a.unwrap(); // ferrum:allow(panicking-call): checked above
    // ferrum:allow(panicking-call): same
    a.unwrap();
    a.unwrap(); // ferrum:allow(panicking-call)
    a.unwrap(); // ferrum:allow(nonsense): why
    let s = \"// ferrum:allow(nonsense)\"; let r = r#\"\" // ferrum:allow(x)\"#; let q = '\"';
}
";
    assert_eq!(
        rules(source),
        [
            (5, Rule::InvalidDirective),
            (5, Rule::PanickingCall),
            (6, Rule::InvalidDirective),
            (6, Rule::PanickingCall)
        ]
    );
}

#[test]
fn undeclared_effects_are_errors() {
    let manifest = ("Cargo.toml", "[package]\nname = \"x\"\n");
    let lib = "//! Docs.\n//! ferrum:needs Fs\nmod a;\nfn f() { std::fs::read(p); }\n#[cfg(test)]\nmod t { fn f() { std::env::var(x); } }\n";
    let a = "use std::time::{Duration, Instant};\nfn f(d: Duration) {\n    Instant::now();\n    env!(\"X\");\n}\n";
    let report = run(&[manifest, ("src/lib.rs", lib), ("src/a.rs", a)]);
    let found: Vec<_> = report.findings.iter().map(|f| (f.line, f.rule)).collect();
    assert_eq!(found, [(3, Rule::UndeclaredEffect)]);
    assert_eq!(report.crates[0].used, [Effect::Fs, Effect::Time].into());

    let without = run(&[manifest, ("src/lib.rs", a)]);
    assert_eq!(without.findings, []);
    assert_eq!(without.crates[0].declared, None);

    let unknown = run(&[manifest, ("src/lib.rs", "//! ferrum:needs Disk\n")]);
    assert_eq!(unknown.findings[0].rule, Rule::InvalidDirective);
}

#[test]
fn unused_dependencies() {
    let manifest = "[package]
name = \"x\"
[dependencies]
used-one = { version = \"1\", features = [
  \"not-a-dep\",
] }
Cased = \"1\"
idle = \"1\" # comment
[dependencies.idle-table]
version = \"1\"
[dev-dependencies]
ws.workspace = true
";
    let report = run(&[
        ("Cargo.toml", manifest),
        ("src/lib.rs", "use used_one::A; use cased::B;"),
        // A nested crate does not count as using its parent's dependencies.
        ("inner/Cargo.toml", "[package]\nname = \"inner\"\n"),
        ("inner/src/lib.rs", "use idle::A;"),
    ]);
    let found: Vec<_> = report.findings.iter().map(|f| (f.line, f.rule)).collect();
    assert_eq!(found, [(8, Rule::UnusedDependency), (9, Rule::UnusedDependency), (12, Rule::UnusedDependency)]);
}

#[test]
fn unparsable_files_are_reported_and_do_not_stop_the_audit() {
    let report = run(&[("src/a.rs", "fn f( {\n"), ("src/b.rs", "fn f() { a.unwrap(); }")]);
    let found: Vec<_> = report.findings.iter().map(|f| f.rule).collect();
    assert_eq!(found, [Rule::Unparsable, Rule::PanickingCall]);
    assert_eq!(report.errors(), 1);
}

#[test]
fn routes_lists_each_method() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("r.rs");
    let source = "fn r() {
    Router::new()
        .route(\"/posts\", get(posts::index).post(posts::store).layer(auth))
        .route(\"/\", axum::routing::get(|| async { \"hi\" }))
        .route(name, get(skipped))
}
";
    fs::write(&file, source).unwrap();
    let found: Vec<_> = ferrum_audit::routes(&file)
        .unwrap()
        .into_iter()
        .map(|r| (r.method, r.path, r.handler, r.line))
        .collect();
    let expected = [("GET", "/", "<closure>", 4), ("GET", "/posts", "posts::index", 3), ("POST", "/posts", "posts::store", 3)];
    assert_eq!(found, expected.map(|(m, p, h, l)| (m.to_owned(), p.to_owned(), h.to_owned(), l)));
}
