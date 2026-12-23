use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use ferrum_shared_models::{FerrumDsl, Module};

/// Parse a `grafo.yaml` file into a [`Module`] structure.
///
/// The function reads the YAML from disk and converts it into the shared
/// model representation used across the project.

pub fn parse_yaml<P: AsRef<Path>>(path: P) -> Result<Module> {
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read file: {}", path.as_ref().display()))?;

    let module: Module = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse YAML from: {}", path.as_ref().display()))?;

    Ok(module)
}

/// Parse a `grafo.yaml` file written in the new DSL format into a [`FerrumDsl`] structure.
pub fn parse_dsl_yaml<P: AsRef<Path>>(path: P) -> Result<FerrumDsl> {
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read file: {}", path.as_ref().display()))?;

    // Unknown keys are ignored by serde, so a removed section has to be
    // rejected here or its content would silently generate nothing.
    let raw: serde_yaml::Value = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse YAML from: {}", path.as_ref().display()))?;
    if raw.get("iot").is_some() {
        anyhow::bail!(
            "{}: the `iot` section is no longer supported",
            path.as_ref().display()
        );
    }

    let dsl: FerrumDsl = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse YAML from: {}", path.as_ref().display()))?;

    Ok(dsl)
}

/// Whether `path` uses the `app:` DSL rather than the single-module
/// `module:`/`nodes:` graph format.
pub fn is_dsl_file<P: AsRef<Path>>(path: P) -> Result<bool> {
    let path = path.as_ref();
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;
    let value: serde_yaml::Value = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse YAML from: {}", path.display()))?;
    Ok(value.get("app").is_some())
}

/// Read a file in either format into its modules.
pub fn load_modules<P: AsRef<Path>>(path: P) -> Result<Vec<Module>> {
    if is_dsl_file(&path)? {
        Ok(crate::project_to_modules(&mut parse_dsl_yaml(&path)?)?)
    } else {
        Ok(vec![parse_yaml(&path)?])
    }
}
