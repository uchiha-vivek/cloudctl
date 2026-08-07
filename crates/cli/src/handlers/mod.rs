//! Command handlers: thin orchestration over `cloudctl-*` business-logic
//! crates. No discovery, diffing, or rendering logic lives here — only
//! wiring (resolve scope, call a crate, print the result).

pub mod diff;
pub mod graph;
pub mod inventory;
pub mod snapshot;
pub mod version;
