//! Data types describing the result of comparing two snapshots.
//!
//! The actual comparison logic lives in `cloudctl-diff`; this module only
//! defines the (de)serializable shape of the result so `cloudctl-output`
//! can render it without depending on the diff engine.

use serde::{Deserialize, Serialize};

/// The kind of change detected for a single resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Removed,
    Modified,
}

/// A single field-level change within a modified resource, e.g.
/// `vm_size: Standard_D4s_v5 -> Standard_D8s_v5`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldChange {
    /// Dotted path of the changed field, e.g. `"vm_size"` or `"rules[443]"`.
    pub field: String,
    /// Value before the change (`None` if newly added).
    pub old_value: Option<String>,
    /// Value after the change (`None` if removed).
    pub new_value: Option<String>,
}

/// A single resource-level entry in a [`DiffResult`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceDiff {
    /// Resource ID this entry describes.
    pub resource_id: String,
    /// Human-readable resource name.
    pub resource_name: String,
    /// Resource kind, e.g. `"virtual_machine"`.
    pub kind: String,
    /// What happened to the resource.
    pub change: ChangeKind,
    /// Field-level changes; empty for [`ChangeKind::Added`]/[`ChangeKind::Removed`].
    #[serde(default)]
    pub field_changes: Vec<FieldChange>,
}

/// The full result of comparing a "current" resource set against a
/// previously saved snapshot.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffResult {
    /// Every detected change, in deterministic (kind, then ID) order.
    pub entries: Vec<ResourceDiff>,
    /// Kinds where removal detection was suppressed because either the
    /// stored snapshot or the live scan could not fully enumerate them.
    /// Renderers surface these so a partial scan is never mistaken for a
    /// clean one.
    #[serde(default)]
    pub incomplete_kinds: Vec<String>,
}

impl DiffResult {
    /// `true` when no resources were added, removed, or modified.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Count of entries matching a given [`ChangeKind`].
    pub fn count(&self, kind: ChangeKind) -> usize {
        self.entries.iter().filter(|e| e.change == kind).count()
    }
}
