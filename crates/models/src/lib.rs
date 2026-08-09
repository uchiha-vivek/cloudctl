//! Pure, serde-serializable data models shared by every `cloudctl` crate.
//!
//! This crate must never depend on a cloud SDK. Provider crates translate
//! their SDK types into the models defined here; everything downstream
//! (snapshot, diff, inventory, graph, output) operates only on these types.

mod diff;
mod graph;
mod resource;
mod snapshot;

pub use diff::{ChangeKind, DiffResult, FieldChange, ResourceDiff};
pub use graph::{GraphEdge, GraphExport, GraphNode};
pub use resource::{
    canonical_id, ManagedDisk, ManagedIdentity, NetworkInterface, NetworkSecurityGroup, PublicIp,
    Resource, ResourceMeta, SecurityRule, Subnet, Tags, VirtualMachine, VirtualNetwork,
    VmExtension,
};
pub use snapshot::{Snapshot, SnapshotMetadata, SNAPSHOT_FORMAT_VERSION};
