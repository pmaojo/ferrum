//! Running [vord](https://github.com/pmaojo/vord) next to Ferrum's own audit.
//!
//! vord is called as a program instead of linked as a library, so its parsers
//! for other languages do not become dependencies of Ferrum.

use anyhow::{anyhow, bail, Context, Result};
use ferrum_audit::{Rule, Severity};
use serde::Deserialize;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Deserialize)]
struct Scan {
    issues: Vec<Issue>,
    /// Security-sensitive code that needs a human decision.
    hotspots: Vec<Issue>,
    quality_gate: Gate,
}

#[derive(Deserialize)]
struct Issue {
    rule: String,
    #[serde(default)]
    severity: Option<String>,
    file: PathBuf,
    line: usize,
    message: String,
}

#[derive(Deserialize)]
struct Gate {
    status: String,
    conditions: Vec<Condition>,
}

#[derive(Deserialize)]
struct Condition {
    metric: String,
    status: String,
}

/// The rule of ours that reports the same problem as a vord rule.
fn same_problem(vord_rule: &str) -> Option<Rule> {
    match vord_rule {
        "rust:unsafe-undocumented" => Some(Rule::UnsafeWithoutSafety),
        "rust:lock-held-across-await" => Some(Rule::GuardAcrossAwait),
        "rust:blocking-io-in-async" | "rust:blocking-sleep-in-async" => Some(Rule::BlockingInAsync),
        "smells:unwrap-usage" => Some(Rule::PanickingCall),
        _ => None,
    }
}

fn run(command: &mut Command) -> Result<std::process::Output> {
    command.output().map_err(|e| match e.kind() {
        ErrorKind::NotFound => anyhow!("vord is not on PATH; install it from https://github.com/pmaojo/vord"),
        _ => anyhow!(e).context("cannot run vord"),
    })
}

fn scan(path: &Path) -> Result<Scan> {
    // Without a cache or a baseline the scan leaves no files behind.
    let out = run(Command::new("vord")
        .args(["scan", "--format", "json", "--no-cache", "--no-baseline"])
        .arg(path))?;
    if !out.status.success() {
        bail!("vord scan failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    serde_json::from_slice(&out.stdout).context("cannot read the output of vord scan")
}

/// Audit with Ferrum and vord and print one report. Fails on an audit error
/// or when vord's quality gate fails.
pub fn check(path: PathBuf, json: bool) -> Result<()> {
    let report = ferrum_audit::audit(&path)?;
    let scan = scan(&path)?;

    let mut findings = Vec::new();
    for f in &report.findings {
        let severity = match f.rule.severity() {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let rule = format!("ferrum:{}", f.rule.name());
        findings.push((f.file.clone(), f.line, severity.to_owned(), rule, f.message.clone(), Some(f.rule.help())));
    }
    for issue in scan.issues.into_iter().chain(scan.hotspots) {
        // vord names files relative to the directory it scanned.
        let file = if path.is_file() { path.clone() } else { path.join(&issue.file) };
        let ours = same_problem(&issue.rule);
        let repeated = report
            .findings
            .iter()
            .any(|f| Some(f.rule) == ours && f.file == file && f.line == issue.line);
        if !repeated {
            let severity = issue.severity.unwrap_or_else(|| "review".to_owned());
            findings.push((file, issue.line, severity, issue.rule, issue.message, None));
        }
    }
    findings.sort();

    let failed: Vec<_> = scan
        .quality_gate
        .conditions
        .iter()
        .filter(|c| c.status == "failed")
        .map(|c| c.metric.as_str())
        .collect();
    let gate_failed = scan.quality_gate.status == "FAILED";
    let errors = report.errors();

    if json {
        let list: Vec<_> = findings
            .iter()
            .map(|(file, line, severity, rule, message, help)| {
                serde_json::json!({
                    "file": file, "line": line, "severity": severity,
                    "rule": rule, "message": message, "help": help,
                })
            })
            .collect();
        let out = serde_json::json!({
            "passed": errors == 0 && !gate_failed,
            "audit_errors": errors,
            "gate": { "status": scan.quality_gate.status, "failed": failed },
            "findings": list,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        for (file, line, severity, rule, message, _) in &findings {
            println!("{}:{line}: {severity} [{rule}] {message}", file.display());
        }
        println!("{} finding(s); vord gate: {}", findings.len(), scan.quality_gate.status);
    }
    if errors > 0 || gate_failed {
        bail!("check failed: {errors} audit error(s), failed gate conditions: [{}]", failed.join(", "));
    }
    Ok(())
}

/// Let vord judge the writes of coding agents in `dir`, and offer them its
/// MCP server.
pub fn install_guard(dir: &Path) -> Result<()> {
    let out = run(Command::new("vord").args(["hook", "install"]).current_dir(dir))?;
    if !out.status.success() {
        bail!("vord hook install failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    print!("{}", String::from_utf8_lossy(&out.stdout));

    let path = dir.join(".mcp.json");
    let config = serde_json::json!({
        "mcpServers": { "vord": { "command": "vord", "args": ["mcp"] } }
    });
    if path.exists() {
        println!("kept {}; to use vord's MCP server, merge this into it: {config}", path.display());
    } else {
        std::fs::write(&path, format!("{config:#}\n")).with_context(|| format!("cannot write {}", path.display()))?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
