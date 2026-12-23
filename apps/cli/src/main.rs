use anyhow::Result;
use clap::Parser;
use ferrum_cli::{
    add_plugin, agents, check, analyze, audit, build, compile, deploy, dev, doctor, explain,
    extract_i18n, generate_graph, generate_usecase, holes, init, list_plugins,
    make_entity, make_job, make_policy, make_resource, make_scaffold, migrate,
    plugin_docs, remove_plugin, routes, Cli, Commands,
};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Compile {
            files,
            output,
            templates,
            module,
            graph,
        } => compile(files, output, templates, module, graph),
        Commands::GenerateUsecase { name, output } => {
            generate_usecase(name, output)
        }
        Commands::Dev {
            docker,
            with_ai,
        } => dev(docker, with_ai),
        Commands::Init {
            name,
            with_ai,
            with_db,
            db_type,
            with_auth,
            with_jobs,
            with_uploads,
            frontend,
            api_only,
            nostarter,
            interactive,
        } => init(
            name,
            with_ai,
            with_db,
            db_type,
            with_auth,
            with_jobs,
            with_uploads,
            frontend,
            nostarter,
            api_only,
            interactive,
        ),
        Commands::Migrate {} => migrate(),
        Commands::Doctor {} => doctor(),
        Commands::Add { plugin } => add_plugin(plugin),
        Commands::Remove { plugin } => remove_plugin(plugin),
        Commands::List {} => list_plugins(),
        Commands::Explain { file } => explain(file),
        Commands::Docs { plugin } => plugin_docs(plugin),
        Commands::I18n { dir, output } => extract_i18n(dir, output),
        Commands::Graph { file, output } => generate_graph(file, output),
        Commands::Holes { dir, json } => holes(dir, json),
        Commands::Analyze { file, json, bottleneck } => {
            analyze(file, json, bottleneck)
        }
        Commands::Agents { dir, force, guard } => agents(dir, force, guard),
        Commands::Check { path, json } => check(path, json),
        Commands::Routes { path, json } => routes(path, json),
        Commands::Audit {
            path,
            json,
            deny_warnings,
        } => audit(path, json, deny_warnings),
        Commands::Build { target } => build(target),
        Commands::Deploy { provider } => deploy(provider),
        Commands::MakeResource {
            name,
            resource_type,
            file,
        } => make_resource(name, resource_type, file),
        Commands::MakeJob {
            name,
            schedule,
            handler,
            file,
        } => make_job(name, schedule, handler, file),
        Commands::MakePolicy { name, guard, file } => make_policy(name, guard, file),
        Commands::MakeEntity {
            name,
            fields,
            derive_from,
            file,
            templates,
        } => make_entity(name, fields, derive_from, file, templates),
        Commands::MakeScaffold {
            name,
            fields,
            file,
            templates,
        } => make_scaffold(name, fields, file, templates),
    }
}
