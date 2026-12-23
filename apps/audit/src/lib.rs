//! Static audit of Rust sources.
//!
//! The rules cover problems that `rustc` accepts and that need a decision
//! from whoever wrote the code, so they complement Clippy rather than repeat
//! it. The analysis is syntactic: it sees names, not types.
//!
//! * Silence one finding with `// ferrum:allow(rule-name): reason` on the
//!   same line or the line above. The reason is mandatory.
//! * Declare what a crate may touch with `//! ferrum:needs Fs, Env` in its
//!   `lib.rs` or `main.rs`. Any other effect is then an error. An empty list
//!   (`//! ferrum:needs`) declares a pure crate.

mod effects;
mod manifest;
mod routes;
mod rules;
mod source;

pub use effects::Effect;
pub use routes::{routes, Route};

use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    UnsafeWithoutSafety,
    GuardAcrossAwait,
    BlockingInAsync,
    UndeclaredEffect,
    InvalidDirective,
    Unparsable,
    Unfinished,
    PanickingCall,
    SwappableIds,
    BoolParams,
    UnusedDependency,
}

impl Rule {
    pub const ALL: [Rule; 11] = [
        Rule::UnsafeWithoutSafety,
        Rule::GuardAcrossAwait,
        Rule::BlockingInAsync,
        Rule::UndeclaredEffect,
        Rule::InvalidDirective,
        Rule::Unparsable,
        Rule::Unfinished,
        Rule::PanickingCall,
        Rule::SwappableIds,
        Rule::BoolParams,
        Rule::UnusedDependency,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Rule::UnsafeWithoutSafety => "unsafe-without-safety",
            Rule::GuardAcrossAwait => "guard-across-await",
            Rule::BlockingInAsync => "blocking-in-async",
            Rule::UndeclaredEffect => "undeclared-effect",
            Rule::InvalidDirective => "invalid-directive",
            Rule::Unparsable => "unparsable",
            Rule::Unfinished => "unfinished",
            Rule::PanickingCall => "panicking-call",
            Rule::SwappableIds => "swappable-ids",
            Rule::BoolParams => "bool-params",
            Rule::UnusedDependency => "unused-dependency",
        }
    }

    pub fn from_name(name: &str) -> Option<Rule> {
        Rule::ALL.into_iter().find(|r| r.name() == name)
    }

    pub fn severity(self) -> Severity {
        match self {
            Rule::UnsafeWithoutSafety
            | Rule::GuardAcrossAwait
            | Rule::BlockingInAsync
            | Rule::UndeclaredEffect
            | Rule::InvalidDirective
            | Rule::Unparsable => Severity::Error,
            Rule::Unfinished
            | Rule::PanickingCall
            | Rule::SwappableIds
            | Rule::BoolParams
            | Rule::UnusedDependency => Severity::Warning,
        }
    }

    /// What to do about a finding of this rule.
    pub fn help(self) -> &'static str {
        match self {
            Rule::UnsafeWithoutSafety => {
                "state why the invariants hold in a `// SAFETY:` comment (`# Safety` docs for an `unsafe fn`)"
            }
            Rule::GuardAcrossAwait => "end the guard's scope, or `drop` it, before awaiting",
            Rule::BlockingInAsync => "use the runtime's async equivalent or `spawn_blocking`",
            Rule::UndeclaredEffect => "remove the call or add the effect to `ferrum:needs`",
            Rule::InvalidDirective => "write `ferrum:allow(rule): reason` or `ferrum:needs Effect, ...`",
            Rule::Unparsable => "fix the syntax error; the file was not audited",
            Rule::Unfinished => "implement it or return an error",
            Rule::PanickingCall => "propagate with `?`, or allow it with the reason it cannot fail",
            Rule::SwappableIds => "give each id a newtype so the compiler rejects swapped arguments",
            Rule::BoolParams => "group the options in a struct or use enums",
            Rule::UnusedDependency => "remove it from Cargo.toml",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub file: PathBuf,
    /// 1-based.
    pub line: usize,
    pub rule: Rule,
    pub message: String,
}

/// Effects found in the non-test code of one crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateEffects {
    pub manifest: PathBuf,
    /// `None` when the crate has no `ferrum:needs` line.
    pub declared: Option<BTreeSet<Effect>>,
    pub used: BTreeSet<Effect>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub crates: Vec<CrateEffects>,
    pub files: usize,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.findings.iter().filter(|f| f.rule.severity() == Severity::Error).count()
    }
}

#[derive(Debug)]
pub struct Error {
    pub path: PathBuf,
    pub source: io::Error,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot read {}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Audit a Rust file, or every crate and Rust file under a directory.
pub fn audit(path: &Path) -> Result<Report, Error> {
    let mut found = source::Found::default();
    source::collect(path, &mut found)?;
    let mut report = Report { files: found.sources.len(), ..Report::default() };
    let mut parsed = Vec::new();
    for file in &found.sources {
        let text = source::read(file)?;
        match source::Source::parse(file.clone(), text) {
            Ok(source) => {
                let effects = rules::check(&source, &mut report.findings);
                parsed.push((source, effects));
            }
            Err(finding) => report.findings.push(finding),
        }
    }
    for path in &found.manifests {
        manifest::check(path, &found.manifests, &parsed, &mut report)?;
    }
    report
        .findings
        .sort_by(|a, b| (&a.file, a.line, a.rule).cmp(&(&b.file, b.line, b.rule)));
    report.findings.dedup();
    Ok(report)
}
