//! Output rendering: human tables, JSON, and YAML for every domain type
//! cloudctl produces (resource lists, diff results, dependency graphs).
//!
//! One [`cloudctl_core::Renderer`] implementation per domain type, because
//! human-readable rendering needs type-specific layout while JSON/YAML
//! rendering is generic (see [`format`]).

mod diff;
mod format;
mod graph;
mod resources;

pub use diff::DiffRenderer;
pub use format::{to_json, to_yaml};
pub use graph::GraphRenderer;
pub use resources::ResourceRenderer;
