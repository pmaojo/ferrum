pub mod commands;

// Re-export CLI types and functions
pub use commands::{
    add_plugin, agents, check, analyze, audit, build, compile, compile_with_formatters, deploy, dev,
    doctor, explain, extract_i18n, generate_graph, generate_usecase, holes, init,
    list_plugins, make_entity, make_job, make_policy, make_resource,
    make_scaffold, migrate, plugin_docs, remove_plugin, routes, Cli, Commands,
};
