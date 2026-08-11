//! Orchestrates a full [`DiffResult`] between two resource sets.

use std::collections::BTreeMap;

use cloudctl_models::{canonical_id, ChangeKind, DiffResult, Resource, ResourceDiff};

use crate::fields::diff_resource;

/// Compare `previous` (typically loaded from a saved `snapshot.yaml`)
/// against `current` (typically freshly discovered from the provider) and
/// return every added, removed, or modified resource.
///
/// Resources are matched by ID; a resource whose ID is unchanged but whose
/// kind changed is reported as removed + added rather than modified,
/// since there is no meaningful field-level comparison across kinds.
///
/// `incomplete_kinds` names kinds that either side could not fully
/// enumerate (a 403 on that namespace, say). Absence cannot be distinguished
/// from unreadability for those kinds, so removals are suppressed for them
/// — otherwise a permissions gap would render as fabricated deletions.
pub fn diff_resources(
    previous: &[Resource],
    current: &[Resource],
    incomplete_kinds: &[String],
) -> DiffResult {
    let previous_by_id: BTreeMap<String, &Resource> = previous
        .iter()
        .map(|r| (canonical_id(&r.meta().id), r))
        .collect();
    let current_by_id: BTreeMap<String, &Resource> = current
        .iter()
        .map(|r| (canonical_id(&r.meta().id), r))
        .collect();

    let mut entries = Vec::new();

    for (id, new_resource) in &current_by_id {
        match previous_by_id.get(id) {
            None => entries.push(entry(new_resource, ChangeKind::Added, Vec::new())),
            Some(old_resource) => match diff_resource(old_resource, new_resource) {
                Some(changes) if !changes.is_empty() => {
                    entries.push(entry(new_resource, ChangeKind::Modified, changes))
                }
                Some(_) => {}
                None => {
                    entries.push(entry(old_resource, ChangeKind::Removed, Vec::new()));
                    entries.push(entry(new_resource, ChangeKind::Added, Vec::new()));
                }
            },
        }
    }

    for (id, old_resource) in &previous_by_id {
        if current_by_id.contains_key(id) {
            continue;
        }
        // A kind we could not fully enumerate cannot support a "removed"
        // claim: its absence from `current` is unknown, not deletion.
        if incomplete_kinds.iter().any(|k| k == old_resource.kind()) {
            continue;
        }
        entries.push(entry(old_resource, ChangeKind::Removed, Vec::new()));
    }

    entries.sort_by(|a, b| {
        (a.kind.as_str(), canonical_id(&a.resource_id))
            .cmp(&(b.kind.as_str(), canonical_id(&b.resource_id)))
    });

    DiffResult {
        entries,
        incomplete_kinds: incomplete_kinds.to_vec(),
    }
}

fn entry(
    resource: &Resource,
    change: ChangeKind,
    field_changes: Vec<cloudctl_models::FieldChange>,
) -> ResourceDiff {
    ResourceDiff {
        resource_id: resource.meta().id.clone(),
        resource_name: resource.meta().name.clone(),
        kind: resource.kind().to_string(),
        change,
        field_changes,
    }
}
