//! Rules that look at one file at a time.

use crate::effects::{Effect, Imports};
use crate::source::Source;
use crate::{Finding, Rule};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ExprMethodCall, Pat, Stmt, Token, Type};

const MAX_BOOL_PARAMS: usize = 2;

/// Check one file; returns the effects of its non-test code by 1-based line.
pub fn check(source: &Source, findings: &mut Vec<Finding>) -> Vec<(usize, Effect)> {
    source.check_directives(findings);
    let mut checker = Checker {
        source,
        imports: Imports::of(&source.ast),
        in_test: source.is_test_target(),
        in_async: false,
        stmt_line: 0,
        findings,
        effects: Vec::new(),
    };
    checker.visit_file(&source.ast);
    checker.effects
}

struct Checker<'a> {
    source: &'a Source,
    imports: Imports,
    in_test: bool,
    in_async: bool,
    /// Where the innermost statement being visited starts.
    stmt_line: usize,
    findings: &'a mut Vec<Finding>,
    effects: Vec<(usize, Effect)>,
}

impl Checker<'_> {
    fn report(&mut self, line: usize, rule: Rule, message: impl Into<String>) {
        if !self.source.allows(line, rule) {
            self.findings.push(Finding {
                file: self.source.path.clone(),
                line,
                rule,
                message: message.into(),
            });
        }
    }

    /// Visit an item with `in_test`/`in_async` set for its extent.
    fn scoped(&mut self, test: bool, in_async: bool, visit: impl FnOnce(&mut Self)) {
        let saved = (self.in_test, self.in_async);
        self.in_test |= test;
        self.in_async = in_async;
        visit(self);
        (self.in_test, self.in_async) = saved;
    }

    fn effect(&mut self, line: usize, effect: Effect) {
        if !self.in_test {
            self.effects.push((line, effect));
        }
    }

    /// Whether the statement or item starting on a 1-based line has a safety
    /// comment on it or in the comments and attributes directly above it.
    fn has_safety_comment(&self, line: usize) -> bool {
        let mentions = |index: usize| {
            self.source
                .comments
                .get(&index)
                .is_some_and(|c| c.contains("SAFETY:") || c.contains("# Safety"))
        };
        let index = line.saturating_sub(1);
        if mentions(index) {
            return true;
        }
        (0..index)
            .rev()
            .take_while(|&i| self.source.is_comment(i) || self.source.lines[i].trim_start().starts_with("#["))
            .any(mentions)
    }

    fn check_signature(&mut self, sig: &syn::Signature) {
        if self.in_test {
            return;
        }
        let params: Vec<(String, &Type)> = sig
            .inputs
            .iter()
            .filter_map(|arg| match arg {
                syn::FnArg::Typed(arg) => match &*arg.pat {
                    Pat::Ident(name) => Some((name.ident.to_string(), &*arg.ty)),
                    _ => None,
                },
                syn::FnArg::Receiver(_) => None,
            })
            .collect();
        let line = sig.ident.span().start().line;

        let bools = params.iter().filter(|(_, ty)| primitive(ty) == Some("bool")).count();
        if bools > MAX_BOOL_PARAMS {
            self.report(line, Rule::BoolParams, format!("`{}` takes {bools} `bool` parameters", sig.ident));
        }

        let ids: Vec<(&str, &'static str)> = params
            .iter()
            .filter(|(name, _)| name == "id" || name.ends_with("_id"))
            .filter_map(|(name, ty)| Some((name.as_str(), primitive(ty)?)))
            .collect();
        for (i, (first, ty)) in ids.iter().enumerate() {
            if let Some((second, _)) = ids[i + 1..].iter().find(|(_, other)| other == ty) {
                let message = format!("`{first}` and `{second}` of `{}` are both `{ty}`", sig.ident);
                self.report(line, Rule::SwappableIds, message);
                break;
            }
        }
    }
}

/// Name of a primitive or string type, looking through references.
fn primitive(ty: &Type) -> Option<&'static str> {
    const NAMES: [&str; 16] = [
        "bool", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "str",
        "String", "Uuid",
    ];
    match ty {
        Type::Reference(reference) => primitive(&reference.elem),
        Type::Path(path) => {
            let last = path.path.segments.last()?;
            NAMES.into_iter().find(|name| last.ident == name)
        }
        _ => None,
    }
}

/// `#[test]`, `#[tokio::test]` or `#[cfg(test)]`.
fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().segments.last().is_some_and(|s| s.ident == "test")
            || attr.path().is_ident("cfg")
                && attr.parse_args::<syn::Path>().is_ok_and(|p| p.is_ident("test"))
    })
}

fn is_std_lock(call: &ExprMethodCall) -> bool {
    call.args.is_empty() && (call.method == "lock" || call.method == "read" || call.method == "write")
}

/// Whether an initializer leaves a synchronous lock guard in the variable:
/// `x.lock()`, optionally unwrapped. An awaited lock is an async one.
fn is_guard(expr: &Expr) -> bool {
    match expr {
        Expr::Try(inner) => is_guard(&inner.expr),
        Expr::MethodCall(call) => {
            is_std_lock(call)
                || (call.method == "unwrap" || call.method == "expect" || call.method == "unwrap_or_else")
                    && is_guard(&call.receiver)
        }
        _ => false,
    }
}

/// Finds the first `.await` that runs as part of the visited code.
#[derive(Default)]
struct FindAwait(Option<usize>);

impl<'ast> Visit<'ast> for FindAwait {
    fn visit_expr_await(&mut self, expr: &'ast syn::ExprAwait) {
        self.0.get_or_insert(expr.await_token.span.start().line);
    }
    fn visit_expr_async(&mut self, _: &'ast syn::ExprAsync) {}
    fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {}
    fn visit_item(&mut self, _: &'ast syn::Item) {}
}

fn drops(stmt: &Stmt, guard: &syn::Ident) -> bool {
    let Stmt::Expr(Expr::Call(call), _) = stmt else {
        return false;
    };
    let is_drop = matches!(&*call.func, Expr::Path(f) if f.path.segments.last().is_some_and(|s| s.ident == "drop"));
    is_drop && matches!(call.args.first(), Some(Expr::Path(arg)) if arg.path.is_ident(guard))
}

impl<'ast> Visit<'ast> for Checker<'_> {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.scoped(is_test(&item.attrs), false, |c| visit::visit_item_mod(c, item));
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.scoped(is_test(&item.attrs), item.sig.asyncness.is_some(), |c| {
            c.check_signature(&item.sig);
            visit::visit_item_fn(c, item);
        });
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.scoped(is_test(&item.attrs), item.sig.asyncness.is_some(), |c| {
            c.check_signature(&item.sig);
            visit::visit_impl_item_fn(c, item);
        });
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        self.scoped(false, item.sig.asyncness.is_some(), |c| {
            c.check_signature(&item.sig);
            visit::visit_trait_item_fn(c, item);
        });
    }

    fn visit_signature(&mut self, sig: &'ast syn::Signature) {
        if let Some(token) = &sig.unsafety {
            let line = token.span.start().line;
            if !self.has_safety_comment(line) {
                self.report(line, Rule::UnsafeWithoutSafety, format!("`unsafe fn {}` does not document its contract", sig.ident));
            }
        }
        visit::visit_signature(self, sig);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if let Some(token) = &item.unsafety {
            let line = token.span.start().line;
            if !self.has_safety_comment(line) {
                self.report(line, Rule::UnsafeWithoutSafety, "`unsafe impl` without a safety comment");
            }
        }
        visit::visit_item_impl(self, item);
    }

    fn visit_item_foreign_mod(&mut self, item: &'ast syn::ItemForeignMod) {
        self.effect(item.abi.extern_token.span.start().line, Effect::Ffi);
        visit::visit_item_foreign_mod(self, item);
    }

    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        let outer = std::mem::replace(&mut self.stmt_line, stmt.span().start().line);
        visit::visit_stmt(self, stmt);
        self.stmt_line = outer;
    }

    fn visit_expr_unsafe(&mut self, expr: &'ast syn::ExprUnsafe) {
        let line = expr.unsafe_token.span.start().line;
        // The comment may be above the block, above the statement it is part
        // of, or on the first line inside it.
        let places = [line, self.stmt_line, line + 1];
        if !places.into_iter().any(|l| self.has_safety_comment(l)) {
            self.report(line, Rule::UnsafeWithoutSafety, "`unsafe` block without a safety comment");
        }
        visit::visit_expr_unsafe(self, expr);
    }

    fn visit_expr_async(&mut self, expr: &'ast syn::ExprAsync) {
        self.scoped(false, true, |c| visit::visit_expr_async(c, expr));
    }

    fn visit_expr_closure(&mut self, expr: &'ast syn::ExprClosure) {
        // A closure may be handed to `spawn_blocking`.
        self.scoped(false, expr.asyncness.is_some(), |c| visit::visit_expr_closure(c, expr));
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        for (index, stmt) in block.stmts.iter().enumerate() {
            let Stmt::Local(local) = stmt else { continue };
            let pat = match &local.pat {
                Pat::Type(typed) => &*typed.pat,
                pat => pat,
            };
            let (Pat::Ident(name), Some(init)) = (pat, &local.init) else {
                continue;
            };
            if !is_guard(&init.expr) {
                continue;
            }
            let mut awaits = FindAwait::default();
            for later in &block.stmts[index + 1..] {
                if drops(later, &name.ident) {
                    break;
                }
                awaits.visit_stmt(later);
            }
            if let Some(line) = awaits.0 {
                self.report(line, Rule::GuardAcrossAwait, format!("lock guard `{}` is held across this `.await`", name.ident));
            }
        }
        visit::visit_block(self, block);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let name = &call.method;
        let panics = name == "unwrap" && call.args.is_empty() || name == "expect" && call.args.len() == 1;
        // Unwrapping a lock only fails if another thread already panicked.
        let on_lock = matches!(&*call.receiver, Expr::MethodCall(inner) if is_std_lock(inner));
        if panics && !on_lock && !self.in_test {
            self.report(name.span().start().line, Rule::PanickingCall, format!("`.{name}()` panics on failure"));
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let full = self.imports.resolve(path);
        let line = path.span().start().line;
        if let Some(effect) = Effect::of_path(&full) {
            self.effect(line, effect);
        }
        visit::visit_path(self, path);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let (true, Expr::Path(func)) = (self.in_async, &*call.func) {
            let full = self.imports.resolve(&func.path);
            let parts: Vec<&str> = full.iter().map(String::as_str).collect();
            let blocking = matches!(
                parts[..],
                ["std", "fs", ..]
                    | ["std", "thread", "sleep"]
                    | ["std", "io", "stdin"]
                    | ["std", "net", "TcpStream" | "TcpListener" | "UdpSocket", ..]
                    | ["reqwest", "blocking", ..]
            );
            if blocking {
                let line = func.path.span().start().line;
                self.report(line, Rule::BlockingInAsync, format!("`{}` blocks the async executor", parts.join("::")));
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let line = mac.path.span().start().line;
        if let Some(name) = mac.path.segments.last().map(|s| s.ident.to_string()) {
            match name.as_str() {
                "todo" | "unimplemented" if !self.in_test => {
                    self.report(line, Rule::Unfinished, format!("`{name}!` panics when reached"));
                }
                "println" | "print" | "eprintln" | "eprint" => self.effect(line, Effect::Stdio),
                _ => {}
            }
        }
        // Look inside macros whose arguments are ordinary expressions.
        if let Ok(args) = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            for arg in &args {
                Visit::visit_expr(self, arg);
            }
        }
    }
}
