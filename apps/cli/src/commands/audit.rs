use anyhow::{bail, Result};
use ferrum_audit::{Effect, Report, Severity};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Run the audit and print it. Fails when there are errors, or warnings with
/// `deny_warnings`, so it can gate CI.
pub fn audit(path: PathBuf, json: bool, deny_warnings: bool) -> Result<()> {
    let report = ferrum_audit::audit(&path)?;
    let errors = report.errors();
    let warnings = report.findings.len() - errors;
    if json {
        println!("{}", serde_json::to_string_pretty(&to_json(&report))?);
    } else {
        for f in &report.findings {
            println!("{}:{}: {} [{}] {}", f.file.display(), f.line, label(f.rule.severity()), f.rule.name(), f.message);
            println!("    help: {}", f.rule.help());
        }
        println!("{} file(s): {errors} error(s), {warnings} warning(s)", report.files);
    }
    if errors > 0 || deny_warnings && warnings > 0 {
        bail!("audit failed with {errors} error(s) and {warnings} warning(s)");
    }
    Ok(())
}

fn label(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

fn to_json(report: &Report) -> serde_json::Value {
    let names = |effects: &BTreeSet<Effect>| effects.iter().map(|e| e.name()).collect::<Vec<_>>();
    let findings: Vec<_> = report
        .findings
        .iter()
        .map(|f| {
            serde_json::json!({
                "file": f.file,
                "line": f.line,
                "rule": f.rule.name(),
                "severity": label(f.rule.severity()),
                "message": f.message,
                "help": f.rule.help(),
            })
        })
        .collect();
    let crates: Vec<_> = report
        .crates
        .iter()
        .map(|c| {
            serde_json::json!({
                "manifest": c.manifest,
                "effects_used": names(&c.used),
                "effects_declared": c.declared.as_ref().map(names),
            })
        })
        .collect();
    serde_json::json!({
        "files": report.files,
        "errors": report.errors(),
        "findings": findings,
        "crates": crates,
    })
}
