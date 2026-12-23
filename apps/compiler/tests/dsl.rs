use ferrum_compiler::{parse_dsl_yaml, project_to_modules};
use std::fs;

#[test]
fn convert_dsl_to_modules() {
    let yaml = r#"app:
  name: demo
modules:
  user:
    entity:
      fields:
        name: string
    usecases:
      hello:
        input:
          name: string
        output: String
        steps:
          - say_hi
forms:
  - name: LoginForm
    submitTo: loginUser
    fields:
      email: string
validations:
  - name: emailIsValid
    appliesTo: user.register.email
    rule: "regex /@/"
"#;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dsl.yaml");
    fs::write(&file, yaml).unwrap();
    let mut project = parse_dsl_yaml(&file).unwrap();
    let modules = project_to_modules(&mut project).unwrap();
    assert_eq!(modules.len(), 3);
    let m = &modules[0];
    assert_eq!(m.name, "user");
    assert_eq!(m.nodes.len(), 2); // entity + usecase
    assert!(m
        .nodes
        .iter()
        .any(|n| n.node_type == ferrum_compiler::NodeType::Entity));
    assert!(m
        .nodes
        .iter()
        .any(|n| n.node_type == ferrum_compiler::NodeType::UseCase));

    // Additional modules for forms and validations
    assert!(modules.iter().any(|m| m.name == "forms"));
    assert!(modules.iter().any(|m| m.name == "validations"));
}

#[test]
fn forms_and_validations_nodes_present() {
    let yaml = r#"app:
  name: demo
forms:
  - name: LoginForm
    submitTo: login
    fields:
      email: string
validations:
  - name: emailIsValid
    appliesTo: demo.login.email
    rule: must_match
"#;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dsl.yaml");
    fs::write(&file, yaml).unwrap();
    let mut project = parse_dsl_yaml(&file).unwrap();
    let modules = project_to_modules(&mut project).unwrap();
    assert!(modules.iter().any(|m| m.name == "forms"));
    assert!(modules.iter().any(|m| m.name == "validations"));
    let all_nodes: Vec<_> = modules.iter().flat_map(|m| &m.nodes).collect();
    assert!(all_nodes
        .iter()
        .any(|n| matches!(n.node_type, ferrum_compiler::NodeType::Form)));
    assert!(all_nodes
        .iter()
        .any(|n| matches!(n.node_type, ferrum_compiler::NodeType::Validation)));
}

#[test]
fn uploads_nodes_present() {
    let yaml = r#"app:
  name: demo
uploads:
  - name: profilePic
    path: /uploads/users
"#;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dsl.yaml");
    fs::write(&file, yaml).unwrap();
    let mut project = parse_dsl_yaml(&file).unwrap();
    let modules = project_to_modules(&mut project).unwrap();
    assert!(modules.iter().any(|m| m.name == "uploads"));
    let all_nodes: Vec<_> = modules.iter().flat_map(|m| &m.nodes).collect();
    assert!(all_nodes
        .iter()
        .any(|n| matches!(n.node_type, ferrum_compiler::NodeType::Upload)));
}

/// `iot:` was removed; it must be reported rather than silently ignored.
#[test]
fn removed_iot_section_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dsl.yaml");
    fs::write(&file, "app:\n  name: demo\niot:\n  - name: sensor\n").unwrap();
    let err = parse_dsl_yaml(&file).unwrap_err();
    assert!(err.to_string().contains("`iot`"), "{err}");
}

/// Both formats reach the same module list.
#[test]
fn load_modules_reads_both_formats() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("graph.yaml");
    fs::write(&file, "module: users\nnodes:\n  - id: getUser\n    type: usecase\n").unwrap();
    assert_eq!(ferrum_compiler::load_modules(&file).unwrap()[0].name, "users");
    fs::write(&file, "app:\n  name: demo\nmodules:\n  posts:\n    usecases: {}\n").unwrap();
    assert_eq!(ferrum_compiler::load_modules(&file).unwrap()[0].name, "posts");
}
