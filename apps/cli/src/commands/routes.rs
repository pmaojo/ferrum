use anyhow::Result;
use std::path::PathBuf;

/// Print the routes found in Rust sources.
pub fn routes(path: PathBuf, json: bool) -> Result<()> {
    let routes = ferrum_audit::routes(&path)?;
    if json {
        let list: Vec<_> = routes
            .iter()
            .map(|r| {
                serde_json::json!({
                    "method": r.method,
                    "path": r.path,
                    "handler": r.handler,
                    "file": r.file,
                    "line": r.line,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&list)?);
        return Ok(());
    }
    for r in &routes {
        println!("{:<7} {:<32} {}  ({}:{})", r.method, r.path, r.handler, r.file.display(), r.line);
    }
    println!("{} route(s)", routes.len());
    Ok(())
}
