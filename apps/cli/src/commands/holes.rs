use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// List every hole under `dir`. A hole is pending while it still contains its
/// AI_FILL marker, so an agent can ask what is left to write.
pub fn holes(dir: PathBuf, json: bool) -> Result<()> {
    let mut found = Vec::new();
    scan(&dir, &mut found)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&found)?);
        return Ok(());
    }
    for hole in &found {
        let state = if hole.pending { "pending" } else { "filled" };
        println!("{}:{}: {} [{state}]", hole.file, hole.line, hole.name);
    }
    let pending = found.iter().filter(|h| h.pending).count();
    println!("{} hole(s), {pending} pending", found.len());
    Ok(())
}

#[derive(serde::Serialize)]
struct HoleReport {
    file: String,
    /// 1-based line of the first line inside the hole.
    line: usize,
    name: String,
    pending: bool,
}

fn scan(dir: &Path, found: &mut Vec<HoleReport>) -> Result<()> {
    let mut entries = std::fs::read_dir(dir)
        .with_context(|| format!("cannot read directory {}", dir.display()))?
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // `templates` holds the markers ferrum emits, not real holes.
            if !matches!(&*name, "target" | "node_modules" | "templates") && !name.starts_with('.') {
                scan(&path, found)?;
            }
        } else if kind.is_file() {
            // Binary files cannot hold markers.
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            let lines: Vec<&str> = content.lines().collect();
            for hole in ferrum_compiler::find_holes(&lines) {
                found.push(HoleReport {
                    file: path.display().to_string(),
                    line: hole.body.start + 1,
                    pending: lines[hole.body].iter().any(|l| l.contains("AI_FILL[")),
                    name: hole.name,
                });
            }
        }
    }
    Ok(())
}
