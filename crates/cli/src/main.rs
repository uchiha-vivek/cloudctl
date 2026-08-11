//! `cloudctl` binary entry point: parses arguments, resolves configuration,
//! and dispatches to a handler. All business logic lives in the
//! `cloudctl-*` library crates.

mod cli;
mod handlers;

use clap::Parser;

use cli::{Cli, Command};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    cloudctl_logging::init(cli.verbose, cli.debug);

    let config = match cloudctl_config::Config::resolve(
        cli.subscription.clone(),
        cli.output_format(),
        cli.verbose,
        cli.debug,
        cli.strict,
    ) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    };

    let result = match cli.command {
        Command::Snapshot {
            resource_group,
            out,
        } => handlers::snapshot::run(resource_group, out, &config).await,
        Command::Diff {
            snapshot_file,
            resource_group,
        } => handlers::diff::run(snapshot_file, resource_group, &config).await,
        Command::Inventory {
            resource_group,
            kind,
            name_contains,
            tag,
        } => handlers::inventory::run(resource_group, kind, name_contains, tag, &config).await,
        Command::Graph {
            resource_group,
            export,
        } => handlers::graph::run(resource_group, export, &config).await,
        Command::Version => {
            handlers::version::run();
            Ok(false)
        }
    };

    match result {
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
        // Partial results: the command produced useful output, but some
        // resource types could not be read. Distinct code so CI can tell it
        // apart from both a clean run and a hard failure.
        Ok(true) => std::process::exit(2),
        Ok(false) => {}
    }
}
