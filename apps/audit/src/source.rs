//! Finding, reading and parsing files, plus the comment directives in them.

use crate::{Error, Finding, Rule};
use proc_macro2::TokenStream;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const ALLOW: &str = "ferrum:allow";

#[derive(Default)]
pub struct Found {
    pub sources: Vec<PathBuf>,
    pub manifests: Vec<PathBuf>,
}

pub fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error { path: path.to_owned(), source })
}

/// Collect sources and manifests in a stable order. Symlinks are not
/// followed below `path`, so a cycle cannot loop.
pub fn collect(path: &Path, found: &mut Found) -> Result<(), Error> {
    let wrap = |source: io::Error| Error { path: path.to_owned(), source };
    if fs::metadata(path).map_err(wrap)?.is_file() {
        found.sources.push(path.to_owned());
        return Ok(());
    }
    let mut entries = fs::read_dir(path)
        .map_err(wrap)?
        .collect::<io::Result<Vec<_>>>()
        .map_err(wrap)?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let child = entry.path();
        let kind = entry.file_type().map_err(wrap)?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if kind.is_dir() {
            if !name.starts_with('.') && !matches!(&*name, "target" | "node_modules") {
                collect(&child, found)?;
            }
        } else if kind.is_file() {
            if name == "Cargo.toml" {
                found.manifests.push(child);
            } else if name.ends_with(".rs") {
                found.sources.push(child);
            }
        }
    }
    Ok(())
}

pub struct Source {
    pub path: PathBuf,
    pub lines: Vec<String>,
    /// The text of the `//` comment on each line that has one, by index.
    pub comments: HashMap<usize, String>,
    pub tokens: TokenStream,
    pub ast: syn::File,
}

impl Source {
    pub fn parse(path: PathBuf, text: String) -> Result<Self, Finding> {
        let parsed = syn::parse_file(&text).and_then(|ast| Ok((ast, text.parse()?)));
        match parsed {
            Ok((ast, tokens)) => {
                let comments = line_comments(&text);
                let lines = text.lines().map(str::to_owned).collect();
                Ok(Self { path, lines, comments, tokens, ast })
            }
            Err(error) => Err(Finding {
                file: path,
                line: error.span().start().line,
                rule: Rule::Unparsable,
                message: error.to_string(),
            }),
        }
    }

    /// Integration tests, benches and examples may panic freely.
    pub fn is_test_target(&self) -> bool {
        self.path.ancestors().skip(1).any(|dir| {
            let name = dir.file_name().and_then(|n| n.to_str());
            matches!(name, Some("tests" | "benches" | "examples"))
                && dir.parent().is_some_and(|root| root.join("Cargo.toml").is_file())
        })
    }

    /// Whether `rule` is allowed on a 1-based line.
    pub fn allows(&self, line: usize, rule: Rule) -> bool {
        let allowed = |index: usize| {
            self.comments
                .get(&index)
                .and_then(|c| parse_allow(c))
                .is_some_and(|parsed| parsed == Ok(rule))
        };
        let Some(index) = line.checked_sub(1) else {
            return false;
        };
        allowed(index) || index.checked_sub(1).is_some_and(|above| self.is_comment(above) && allowed(above))
    }

    /// Whether a 0-based line holds nothing but a comment.
    pub fn is_comment(&self, index: usize) -> bool {
        self.lines.get(index).is_some_and(|l| l.trim_start().starts_with("//"))
    }

    pub fn check_directives(&self, findings: &mut Vec<Finding>) {
        for (index, comment) in &self.comments {
            if let Some(Err(message)) = parse_allow(comment) {
                findings.push(Finding {
                    file: self.path.clone(),
                    line: index + 1,
                    rule: Rule::InvalidDirective,
                    message,
                });
            }
        }
    }
}

/// Parse an allow directive. Doc comments only talk about directives, so
/// they never are one.
fn parse_allow(comment: &str) -> Option<Result<Rule, String>> {
    let rest = comment.trim_start().strip_prefix(ALLOW)?;
    let parsed = rest
        .strip_prefix('(')
        .and_then(|r| r.split_once(')'))
        .ok_or_else(|| "malformed `ferrum:allow`".to_owned())
        .and_then(|(name, reason)| {
            let rule = Rule::from_name(name.trim()).ok_or_else(|| format!("unknown rule `{name}`"))?;
            match reason.trim_start().strip_prefix(':') {
                Some(reason) if !reason.trim().is_empty() => Ok(rule),
                _ => Err(format!("`ferrum:allow({name})` gives no reason")),
            }
        });
    Some(parsed)
}

/// Line comments by 0-based line, without their `//`. Skips over strings,
/// chars and block comments, so a `//` inside a literal is not a comment.
fn line_comments(text: &str) -> HashMap<usize, String> {
    let bytes = text.as_bytes();
    let mut comments = HashMap::new();
    let (mut i, mut line) = (0, 0);
    while i < bytes.len() {
        let end = match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                let end = text[i..].find('\n').map_or(text.len(), |n| i + n);
                comments.insert(line, text[i + 2..end].to_owned());
                end
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => block_comment_end(bytes, i),
            b'"' => string_end(bytes, i + 1),
            b'r' if i == 0 || !is_ident(bytes[i - 1]) || matches!(bytes[i - 1], b'b' | b'c') => {
                raw_string_end(text, i).unwrap_or(i + 1)
            }
            b'\'' => char_end(text, i),
            _ => i + 1,
        };
        line += bytes[i..end].iter().filter(|b| **b == b'\n').count();
        i = end;
    }
    comments
}

fn is_ident(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphanumeric()
}

fn block_comment_end(bytes: &[u8], start: usize) -> usize {
    let (mut i, mut depth) = (start, 0);
    while i < bytes.len() {
        if bytes[i..].starts_with(b"/*") {
            depth += 1;
            i += 2;
        } else if bytes[i..].starts_with(b"*/") {
            depth -= 1;
            i += 2;
            if depth == 0 {
                break;
            }
        } else {
            i += 1;
        }
    }
    i
}

fn string_end(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

fn raw_string_end(text: &str, start: usize) -> Option<usize> {
    let rest = &text[start + 1..];
    let body = rest.trim_start_matches('#');
    let hashes = rest.len() - body.len();
    let body = body.strip_prefix('"')?;
    let close = format!("\"{}", "#".repeat(hashes));
    let length = body.find(&close)?;
    Some(text.len() - body.len() + length + close.len())
}

/// End of a char literal, or just past the quote of a lifetime.
fn char_end(text: &str, start: usize) -> usize {
    let mut chars = text[start + 1..].char_indices();
    match (chars.next(), chars.next()) {
        // The escaped character itself may be a quote.
        (Some((_, '\\')), Some((at, escaped))) => {
            let from = start + 1 + at + escaped.len_utf8();
            text[from..].find('\'').map_or(text.len(), |n| from + n + 1)
        }
        (Some(_), Some((at, '\''))) => start + 1 + at + 1,
        _ => start + 1,
    }
}
