use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Guidance for coding agents. It ships inside the binary, so it always
/// describes the version that is installed.
const FILES: [(&str, &str); 6] = [
    ("AGENTS.md", include_str!("../../agents/AGENTS.md")),
    ("CLAUDE.md", "@AGENTS.md\n"),
    (
        ".agents/skills/audit-rust/SKILL.md",
        include_str!("../../agents/skills/audit-rust/SKILL.md"),
    ),
    (
        ".agents/skills/fill-holes/SKILL.md",
        include_str!("../../agents/skills/fill-holes/SKILL.md"),
    ),
    (
        ".agents/skills/change-the-graph/SKILL.md",
        include_str!("../../agents/skills/change-the-graph/SKILL.md"),
    ),
    (
        ".agents/skills/change-the-graph/references/dsl.md",
        include_str!("../../../../docs/dsl.md"),
    ),
];

/// Write the agent guidance into a project. Existing files are kept unless
/// `force` is set. `guard` also installs vord's write guard.
pub fn agents(dir: PathBuf, force: bool, guard: bool) -> Result<()> {
    for (name, content) in FILES {
        let path = dir.join(name);
        if path.exists() && !force {
            println!("kept {}", path.display());
            continue;
        }
        let parent = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent).with_context(|| format!("cannot create {}", parent.display()))?;
        std::fs::write(&path, content).with_context(|| format!("cannot write {}", path.display()))?;
        println!("wrote {}", path.display());
    }
    if guard {
        super::vord::install_guard(&dir)?;
    }
    Ok(())
}
