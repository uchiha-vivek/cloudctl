//! Argument parsing only — no business logic lives in this module.
//! `main.rs` dispatches a parsed [`Cli`] to the handlers in [`crate::handlers`].

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// cloudctl: Azure environment snapshot, drift detection, inventory, and
/// dependency graph tooling.
#[derive(Debug, Parser)]
#[command(name = "cloudctl", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Azure subscription ID. Falls back to CLOUDCTL_SUBSCRIPTION_ID / AZURE_SUBSCRIPTION_ID.
    #[arg(long, global = true)]
    pub subscription: Option<String>,

    /// Output format: human (default), json, or yaml.
    #[arg(long, global = true, value_name = "FORMAT")]
    pub output: Option<String>,

    /// Shorthand for `--output json`.
    #[arg(long, global = true, conflicts_with = "yaml")]
    pub json: bool,

    /// Shorthand for `--output yaml`.
    #[arg(long, global = true, conflicts_with = "json")]
    pub yaml: bool,

    /// Enable info-level logging.
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Enable debug-level logging.
    #[arg(long, global = true)]
    pub debug: bool,

    /// Fail instead of reporting partial results when one or more resource
    /// types could not be read (e.g. missing permissions on a namespace).
    #[arg(long, global = true)]
    pub strict: bool,
}

impl Cli {
    /// Resolve the `--output`/`--json`/`--yaml` flags into a single format string.
    pub fn output_format(&self) -> Option<String> {
        if self.json {
            Some("json".to_string())
        } else if self.yaml {
            Some("yaml".to_string())
        } else {
            self.output.clone()
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Discover every supported resource in a resource group and write snapshot.yaml
    Snapshot {
        /// Azure resource group to snapshot.
        resource_group: String,
        /// Path to write the snapshot to.
        #[arg(long, default_value = "snapshot.yaml")]
        out: PathBuf,
    },

    /// Compare the current Azure environment against a saved snapshot
    Diff {
        /// Path to a previously generated snapshot.yaml.
        snapshot_file: PathBuf,
        /// Resource group to compare against (defaults to the one recorded in the snapshot).
        #[arg(long)]
        resource_group: Option<String>,
    },

    /// List every discovered resource
    Inventory {
        /// Resource group to inventory (defaults to the whole subscription).
        #[arg(long)]
        resource_group: Option<String>,
        /// Only include resources of this kind, e.g. `virtual_machine`.
        #[arg(long)]
        kind: Option<String>,
        /// Only include resources whose name contains this substring.
        #[arg(long)]
        name_contains: Option<String>,
        /// Only include resources tagged `key=value`.
        #[arg(long, value_parser = parse_tag)]
        tag: Option<(String, String)>,
    },

    /// Generate the resource dependency graph
    Graph {
        /// Resource group to graph (defaults to the whole subscription).
        #[arg(long)]
        resource_group: Option<String>,
        /// Export as `dot` or `mermaid` text instead of `--output` rendering.
        #[arg(long)]
        export: Option<String>,
    },

    /// Print version information
    Version,
}

fn parse_tag(raw: &str) -> Result<(String, String), String> {
    raw.split_once('=')
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .ok_or_else(|| format!("expected KEY=VALUE, got '{raw}'"))
}
