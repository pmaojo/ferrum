//! Rules that need a whole crate: unused dependencies and declared effects.

use crate::effects;
use crate::source::{self, Source};
use crate::Effect;
use crate::{CrateEffects, Error, Finding, Report, Rule};
use proc_macro2::{TokenStream, TokenTree};
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

/// A parsed file and the effects of its code.
pub type Checked = (Source, Vec<(usize, Effect)>);

pub fn check(path: &Path, manifests: &[PathBuf], sources: &[Checked], report: &mut Report) -> Result<(), Error> {
    let text = source::read(path)?;
    let own: Vec<&Checked> = sources.iter().filter(|(s, _)| owner(&s.path, manifests) == Some(path)).collect();
    // A virtual workspace or a crate without readable sources has nothing to check.
    if own.is_empty() {
        return Ok(());
    }
    unused_dependencies(path, &text, &own, report);
    declared_effects(path, &own, report);
    Ok(())
}

/// The manifest in the closest directory above a file.
fn owner<'a>(file: &Path, manifests: &'a [PathBuf]) -> Option<&'a Path> {
    manifests
        .iter()
        .filter(|m| m.parent().is_some_and(|dir| file.starts_with(dir)))
        .max_by_key(|m| m.components().count())
        .map(PathBuf::as_path)
}

fn unused_dependencies(path: &Path, text: &str, own: &[&Checked], report: &mut Report) {
    let mut names = HashSet::new();
    for (source, _) in own {
        identifiers(source.tokens.clone(), &mut names);
    }
    for (line, name) in dependencies(text) {
        if !names.contains(&name.replace('-', "_").to_lowercase()) {
            report.findings.push(Finding {
                file: path.to_owned(),
                line,
                rule: Rule::UnusedDependency,
                message: format!("`{name}` is never named in this crate's sources"),
            });
        }
    }
}

/// Lowercased because a crate's library name can differ in case only, as in
/// `Inflector`.
fn identifiers(tokens: TokenStream, names: &mut HashSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Group(group) => identifiers(group.stream(), names),
            TokenTree::Ident(ident) => {
                names.insert(ident.to_string().to_lowercase());
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

/// Names in the dependency tables of a manifest, with their 1-based lines.
///
/// Reads the two layouts in common use (`name = ...` under a dependency
/// table and `[dependencies.name]`) instead of all of TOML.
fn dependencies(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut in_table = false;
    // Depth of an array or inline table that spans several lines.
    let mut depth = 0_i32;
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        let continued = depth > 0;
        if !continued && line.starts_with('[') {
            let header = line.trim_matches(|c| c == '[' || c == ']');
            in_table = is_dependency_table(header);
            if let Some((table, name)) = header.rsplit_once('.') {
                if is_dependency_table(table) {
                    found.push((index + 1, name.trim_matches('"').to_owned()));
                }
            }
            continue;
        }
        if in_table && !continued {
            if let Some((key, _)) = line.split_once('=') {
                // `name.workspace = true` names the dependency first.
                let name = key.trim().split('.').next().unwrap_or_default();
                found.push((index + 1, name.trim_matches('"').to_owned()));
            }
        }
        for c in line.chars() {
            match c {
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            }
        }
    }
    found
}

fn is_dependency_table(header: &str) -> bool {
    let last = header.rsplit('.').next().unwrap_or_default();
    !header.starts_with("workspace") && matches!(last, "dependencies" | "dev-dependencies" | "build-dependencies")
}

fn declared_effects(path: &Path, own: &[&Checked], report: &mut Report) {
    let Some(dir) = path.parent() else { return };
    let roots = [dir.join("src/lib.rs"), dir.join("src/main.rs")];
    let mut declared = None;
    for (root, _) in own.iter().filter(|(s, _)| roots.contains(&s.path)) {
        match effects::declared(&root.ast) {
            Some(Ok(effects)) => declared.get_or_insert_with(BTreeSet::new).extend(effects),
            Some(Err(name)) => report.findings.push(Finding {
                file: root.path.clone(),
                line: 1,
                rule: Rule::InvalidDirective,
                message: format!("unknown effect `{name}` in `ferrum:needs`"),
            }),
            None => {}
        }
    }

    let mut used = BTreeSet::new();
    for (source, effects) in own {
        used.extend(effects.iter().map(|(_, effect)| *effect));
        let Some(declared) = &declared else { continue };
        for &(line, effect) in effects {
            if !declared.contains(&effect) && !source.allows(line, Rule::UndeclaredEffect) {
                report.findings.push(Finding {
                    file: source.path.clone(),
                    line,
                    rule: Rule::UndeclaredEffect,
                    message: format!("uses `{effect}`, which `ferrum:needs` does not list"),
                });
            }
        }
    }
    report.crates.push(CrateEffects { manifest: path.to_owned(), declared, used });
}
