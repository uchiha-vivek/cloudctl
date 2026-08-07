//! DOT and Mermaid text export for a [`GraphExport`].

use std::collections::HashMap;

use cloudctl_models::GraphExport;

/// Render `graph` as Graphviz DOT.
pub fn to_dot(graph: &GraphExport) -> String {
    let mut out = String::from("digraph cloudctl {\n");
    for node in &graph.nodes {
        out.push_str(&format!(
            "  \"{}\" [label=\"{} ({})\"];\n",
            escape(&node.id),
            escape(&node.label),
            escape(&node.kind)
        ));
    }
    for edge in &graph.edges {
        out.push_str(&format!(
            "  \"{}\" -> \"{}\" [label=\"{}\"];\n",
            escape(&edge.from),
            escape(&edge.to),
            escape(&edge.relationship)
        ));
    }
    out.push_str("}\n");
    out
}

/// Render `graph` as a Mermaid `graph TD` diagram.
///
/// Resource IDs (ARM IDs, containing `/`) are not valid Mermaid node IDs,
/// so nodes are assigned synthetic `n0`, `n1`, ... identifiers; the
/// original name and kind are kept as the node's label.
pub fn to_mermaid(graph: &GraphExport) -> String {
    let mut id_map: HashMap<&str, String> = HashMap::new();
    let mut out = String::from("graph TD\n");

    for (index, node) in graph.nodes.iter().enumerate() {
        let mermaid_id = format!("n{index}");
        out.push_str(&format!(
            "  {mermaid_id}[\"{} ({})\"]\n",
            node.label, node.kind
        ));
        id_map.insert(node.id.as_str(), mermaid_id);
    }

    for edge in &graph.edges {
        if let (Some(from), Some(to)) =
            (id_map.get(edge.from.as_str()), id_map.get(edge.to.as_str()))
        {
            out.push_str(&format!("  {from} -->|{}| {to}\n", edge.relationship));
        }
    }

    out
}

fn escape(value: &str) -> String {
    value.replace('"', "\\\"")
}
