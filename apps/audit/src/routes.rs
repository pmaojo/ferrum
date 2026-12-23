//! Listing the routes of Axum-style routers.

use crate::source::{self, Source};
use crate::Error;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};
use syn::{Expr, ExprMethodCall, Lit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// Upper case, or `ANY`.
    pub method: String,
    /// As written in the call; a prefix added by `.nest` is not included.
    pub path: String,
    /// Path of the handler, or `<closure>` when it has no name.
    pub handler: String,
    pub file: PathBuf,
    pub line: usize,
}

/// Routes declared as `.route("/path", get(handler).post(other))` in a file
/// or anywhere under a directory, outside test targets. Files that do not
/// parse are skipped; [`crate::audit`] reports them.
pub fn routes(path: &Path) -> Result<Vec<Route>, Error> {
    let mut found = source::Found::default();
    source::collect(path, &mut found)?;
    let mut routes = Vec::new();
    for file in found.sources {
        let text = source::read(&file)?;
        let Ok(source) = Source::parse(file, text) else { continue };
        if !source.is_test_target() {
            Finder { file: &source.path, routes: &mut routes }.visit_file(&source.ast);
        }
    }
    routes.sort_by(|a, b| (&a.path, &a.method).cmp(&(&b.path, &b.method)));
    Ok(routes)
}

struct Finder<'a> {
    file: &'a Path,
    routes: &'a mut Vec<Route>,
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "route" && call.args.len() == 2 {
            if let Expr::Lit(syn::ExprLit { lit: Lit::Str(path), .. }) = &call.args[0] {
                self.add(&path.value(), path.span().start().line, &call.args[1]);
            }
        }
        visit::visit_expr_method_call(self, call);
    }
}

impl Finder<'_> {
    /// Walk `get(a).post(b)` from the outside in.
    fn add(&mut self, path: &str, line: usize, methods: &Expr) {
        let (name, args) = match methods {
            Expr::MethodCall(call) => {
                self.add(path, line, &call.receiver);
                (call.method.to_string(), &call.args)
            }
            Expr::Call(call) => match &*call.func {
                Expr::Path(func) => match func.path.segments.last() {
                    Some(last) => (last.ident.to_string(), &call.args),
                    None => return,
                },
                _ => return,
            },
            _ => return,
        };
        // Anything else in the chain is a modifier such as `.layer(...)`.
        const METHODS: [&str; 10] =
            ["get", "post", "put", "patch", "delete", "head", "options", "trace", "connect", "any"];
        if !METHODS.contains(&name.as_str()) {
            return;
        }
        let handler = match args.first() {
            Some(Expr::Path(handler)) => {
                let parts: Vec<_> = handler.path.segments.iter().map(|s| s.ident.to_string()).collect();
                parts.join("::")
            }
            _ => "<closure>".to_owned(),
        };
        self.routes.push(Route {
            method: name.to_uppercase(),
            path: path.to_owned(),
            handler,
            file: self.file.to_owned(),
            line,
        });
    }
}
