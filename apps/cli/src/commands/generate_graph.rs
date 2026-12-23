use anyhow::Result;
use std::path::PathBuf;

pub fn generate_graph(file: PathBuf, output: PathBuf) -> Result<()> {
    use std::fs;

    let modules = ferrum_compiler::load_modules(&file)?;
    let mut dot = String::from("digraph Ferrum {\n");
    for node in modules.iter().flat_map(|m| &m.nodes) {
        dot.push_str(&format!(
            "    \"{}\" [label=\"{} ({:?})\"];\n",
            node.id, node.id, node.node_type
        ));
        for dep in &node.depends_on {
            dot.push_str(&format!("    \"{}\" -> \"{}\";\n", node.id, dep));
        }
    }
    dot.push_str("}\n");
    fs::write(&output, dot)?;
    println!("✅ Graph written to {}", output.display());
    Ok(())
}

