//! Data types for the resource dependency graph.
//!
//! The graph is built by `cloudctl-graph` (using `petgraph` internally);
//! this module only defines the serializable node/edge shape so
//! `cloudctl-output` can render it as JSON/YAML/tables, and so `cloudctl-graph`
//! can turn it into DOT or Mermaid text without exposing `petgraph` types
//! to the rest of the workspace.

use serde::{Deserialize, Serialize};

/// A single resource in the dependency graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphNode {
    /// Resource ID (also used as the node identifier).
    pub id: String,
    /// Human-readable label, e.g. the resource name.
    pub label: String,
    /// Resource kind, e.g. `"virtual_machine"`.
    pub kind: String,
}

/// A directed dependency edge, e.g. `vm -> nic`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    /// Source node ID.
    pub from: String,
    /// Target node ID.
    pub to: String,
    /// Relationship label, e.g. `"attached_to"` or `"member_of"`.
    pub relationship: String,
}

/// The full resource dependency graph for a snapshot/scope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphExport {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}
