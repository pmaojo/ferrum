use std::collections::HashSet;
use std::fmt;

use crate::Module;

/// Errors that can occur when validating a [`Module`].
#[derive(Debug)]
pub enum ValidationError {
    /// Encountered two nodes with the same identifier.
    DuplicateNodeId { id: String },

    /// A node declares a dependency on another node that does not exist.
    UnknownDependency { node: String, dep: String },

    /// A node implements a port that is not defined.
    UnknownPort { node: String, port: String },

    /// Missing required user entity when auth feature is enabled.
    MissingUserEntity,

    /// Validation references a field that does not exist
    UnknownValidationTarget { path: String },

    /// Entity derives from another entity that eventually references itself.
    CircularEntityDerive { entity: String },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateNodeId { id } => write!(f, "duplicate node id: {id}"),
            Self::UnknownDependency { node, dep } => write!(f, "node '{node}' depends on unknown node '{dep}'"),
            Self::UnknownPort { node, port } => write!(f, "node '{node}' implements unknown port '{port}'"),
            Self::MissingUserEntity => write!(f, "auth feature requires a 'user' entity to be defined"),
            Self::UnknownValidationTarget { path } => write!(f, "validation target not found: {path}"),
            Self::CircularEntityDerive { entity } => write!(f, "circular entity derive starting at: {entity}"),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Validate a parsed [`Module`].
///
/// This checks for duplicate node IDs and ensures that all
/// dependencies and implemented ports reference existing nodes.
/// Returns an error describing the first problem encountered.
/// Result type returned by [`validate_module`].
pub type ValidationResult<T> = std::result::Result<T, ValidationError>;

/// Validate a parsed [`Module`].
///
/// This checks for duplicate node IDs and ensures that all dependencies
/// and implemented ports reference existing nodes. Detailed error types
/// are returned for easier diagnostics.
pub fn validate_module(module: &Module) -> ValidationResult<()> {
    let mut ids = HashSet::new();
    for node in &module.nodes {
        if !ids.insert(&node.id) {
            return Err(ValidationError::DuplicateNodeId {
                id: node.id.clone(),
            });
        }
    }

    for node in &module.nodes {
        for dep in &node.depends_on {
            if !ids.contains(dep) {
                return Err(ValidationError::UnknownDependency {
                    node: node.id.clone(),
                    dep: dep.clone(),
                });
            }
        }

        if let Some(port) = &node.implements {
            if !ids.contains(port) {
                return Err(ValidationError::UnknownPort {
                    node: node.id.clone(),
                    port: port.clone(),
                });
            }
        }
    }

    Ok(())
}

use crate::FerrumDsl;

/// Validate feature-level preconditions across modules.
pub fn validate_features(project: &FerrumDsl, modules: &[Module]) -> ValidationResult<()> {
    if project.app.features.contains(&"auth".to_string()) {
        let has_user = modules
            .iter()
            .flat_map(|m| &m.nodes)
            .any(|n| n.id == "user" && matches!(n.node_type, crate::NodeType::Entity));
        if !has_user {
            return Err(ValidationError::MissingUserEntity);
        }
    }

    Ok(())
}

/// Validate that validation rules point to existing usecase fields.
pub fn validate_validations(project: &FerrumDsl, modules: &[Module]) -> ValidationResult<()> {
    let mut valid_paths = HashSet::new();
    for module in modules {
        for node in &module.nodes {
            if matches!(node.node_type, crate::NodeType::UseCase) {
                for field in &node.input {
                    valid_paths.insert(format!("{}.{}.{}", module.name, node.id, field.name));
                }
            }
        }
    }

    for val in &project.validations {
        if !valid_paths.contains(&val.applies_to) {
            return Err(ValidationError::UnknownValidationTarget {
                path: val.applies_to.clone(),
            });
        }
    }

    Ok(())
}

/// Validate multiple [`Module`] instances.
pub fn validate_modules(modules: &[Module]) -> ValidationResult<()> {
    for m in modules {
        validate_module(m)?;
    }
    Ok(())
}
