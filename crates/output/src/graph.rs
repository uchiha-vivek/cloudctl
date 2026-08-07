//! Renders [`GraphExport`] node/edge lists as a human table, JSON, or YAML.
//!
//! DOT and Mermaid export are graph-specific text formats, not one of the
//! `--output` variants, so they are produced directly by `cloudctl-graph`
//! rather than through this [`Renderer`] implementation.

use cloudctl_core::{OutputFormat, Renderer};
use cloudctl_errors::CloudctlResult;
use cloudctl_models::GraphExport;
use comfy_table::{presets::UTF8_FULL, Cell, Table};

use crate::format::{to_json, to_yaml};

/// Renders a [`GraphExport`].
#[derive(Debug, Default, Clone, Copy)]
pub struct GraphRenderer;

impl Renderer<GraphExport> for GraphRenderer {
    fn render(&self, format: OutputFormat, value: &GraphExport) -> CloudctlResult<String> {
        match format {
            OutputFormat::Json => to_json(value),
            OutputFormat::Yaml => to_yaml(value),
            OutputFormat::Human => Ok(render_table(value)),
        }
    }
}

fn render_table(graph: &GraphExport) -> String {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_header(vec!["From", "Relationship", "To"]);

    for edge in &graph.edges {
        let from_label = label_for(graph, &edge.from);
        let to_label = label_for(graph, &edge.to);
        table.add_row(vec![
            Cell::new(from_label),
            Cell::new(&edge.relationship),
            Cell::new(to_label),
        ]);
    }

    if graph.edges.is_empty() {
        return "No dependencies found.".to_string();
    }

    table.to_string()
}

fn label_for<'a>(graph: &'a GraphExport, id: &'a str) -> &'a str {
    graph
        .nodes
        .iter()
        .find(|n| n.id == id)
        .map(|n| n.label.as_str())
        .unwrap_or(id)
}
