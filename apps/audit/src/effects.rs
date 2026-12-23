//! Which parts of the outside world a path from `std` touches.

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use syn::visit::{self, Visit};

/// Something a function does besides computing its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    Env,
    Ffi,
    Fs,
    Net,
    Process,
    Stdio,
    Thread,
    Time,
}

impl Effect {
    pub const ALL: [Effect; 8] = [
        Effect::Env,
        Effect::Ffi,
        Effect::Fs,
        Effect::Net,
        Effect::Process,
        Effect::Stdio,
        Effect::Thread,
        Effect::Time,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Effect::Env => "Env",
            Effect::Ffi => "Ffi",
            Effect::Fs => "Fs",
            Effect::Net => "Net",
            Effect::Process => "Process",
            Effect::Stdio => "Stdio",
            Effect::Thread => "Thread",
            Effect::Time => "Time",
        }
    }

    /// The effect of using a fully resolved path.
    pub fn of_path(path: &[String]) -> Option<Effect> {
        let mut parts = path.iter().map(String::as_str);
        let root = parts.next()?;
        let module = parts.next().unwrap_or_default();
        let item = parts.next().unwrap_or_default();
        match (root, module) {
            ("std" | "tokio", "fs") => Some(Effect::Fs),
            ("std" | "tokio", "net") => match item {
                // Plain values, no socket involved.
                "IpAddr" | "Ipv4Addr" | "Ipv6Addr" | "SocketAddr" | "SocketAddrV4" | "SocketAddrV6" => None,
                _ => Some(Effect::Net),
            },
            ("std" | "tokio", "process") => match item {
                "ExitCode" | "exit" | "abort" | "Termination" => None,
                _ => Some(Effect::Process),
            },
            ("std", "env") => Some(Effect::Env),
            ("std", "thread") => match item {
                "panicking" => None,
                _ => Some(Effect::Thread),
            },
            ("std", "io") => match item {
                "stdin" | "stdout" | "stderr" => Some(Effect::Stdio),
                _ => None,
            },
            ("std", "time") => match (item, parts.next()) {
                ("Instant" | "SystemTime", Some("now")) => Some(Effect::Time),
                _ => None,
            },
            ("reqwest" | "ureq" | "hyper", _) => Some(Effect::Net),
            _ => None,
        }
    }
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The effects listed after `ferrum:needs` in a crate's inner docs, or the
/// first name that is not an effect.
pub fn declared(ast: &syn::File) -> Option<Result<BTreeSet<Effect>, String>> {
    let line = ast.attrs.iter().find_map(|attr| {
        let syn::Meta::NameValue(meta) = &attr.meta else {
            return None;
        };
        let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = &meta.value else {
            return None;
        };
        if !meta.path.is_ident("doc") {
            return None;
        }
        text.value().trim().strip_prefix("ferrum:needs").map(str::to_owned)
    })?;
    let names = line.split(',').map(str::trim).filter(|n| !n.is_empty());
    Some(
        names
            .map(|name| {
                Effect::ALL
                    .into_iter()
                    .find(|e| e.name() == name)
                    .ok_or_else(|| name.to_owned())
            })
            .collect(),
    )
}

/// Names brought in by `use`, mapped to the full path they stand for.
///
/// Imports are pooled per file: a `use` inside one function also resolves
/// names in the others.
#[derive(Default)]
pub struct Imports(HashMap<String, Vec<String>>);

impl Imports {
    pub fn of(ast: &syn::File) -> Self {
        let mut imports = Self::default();
        imports.visit_file(ast);
        imports
    }

    pub fn resolve(&self, path: &syn::Path) -> Vec<String> {
        let mut parts: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if path.leading_colon.is_none() {
            if let Some(full) = parts.first().and_then(|first| self.0.get(first)) {
                parts.splice(..1, full.iter().cloned());
            }
        }
        parts
    }

    fn add(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.add(prefix, &path.tree);
                prefix.pop();
            }
            syn::UseTree::Name(name) => self.bind(prefix, &name.ident, &name.ident),
            syn::UseTree::Rename(rename) => self.bind(prefix, &rename.ident, &rename.rename),
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    self.add(prefix, tree);
                }
            }
            syn::UseTree::Glob(_) => {}
        }
    }

    fn bind(&mut self, prefix: &[String], item: &syn::Ident, alias: &syn::Ident) {
        let mut full = prefix.to_vec();
        let mut alias = alias.to_string();
        if item == "self" {
            if alias == "self" {
                alias = full.last().cloned().unwrap_or_default();
            }
        } else {
            full.push(item.to_string());
        }
        // `use foo;` binds a name to itself and must not recurse.
        self.0.insert(alias, full);
    }
}

impl<'ast> Visit<'ast> for Imports {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.add(&mut Vec::new(), &item.tree);
        visit::visit_item_use(self, item);
    }
}
