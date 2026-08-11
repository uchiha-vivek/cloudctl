//! Semantic diff engine.
//!
//! Compares two resource sets *by meaning*, not by raw JSON/YAML text: a
//! VM's size change is reported as `vm_size: A -> B`, a removed disk is
//! reported as removed, and an NSG rule's port range is reported as a
//! single field change rather than a full-object replacement.

mod engine;
mod fields;

pub use engine::diff_resources;

#[cfg(test)]
mod tests {
    use super::*;
    use cloudctl_models::{ChangeKind, Resource, ResourceMeta, VirtualMachine};

    fn vm(id: &str, size: &str) -> Resource {
        Resource::VirtualMachine(VirtualMachine {
            meta: ResourceMeta {
                id: id.into(),
                name: id.into(),
                location: "eastus".into(),
                tags: Default::default(),
            },
            vm_size: size.into(),
            os_type: "Linux".into(),
            network_interface_ids: vec![],
            managed_identity_ids: vec![],
            extensions: None,
        })
    }

    #[test]
    fn detects_added_resource() {
        let diff = diff_resources(&[], &[vm("vm-1", "Standard_D4s_v5")], &[]);
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Added);
    }

    #[test]
    fn detects_removed_resource() {
        let diff = diff_resources(&[vm("vm-1", "Standard_D4s_v5")], &[], &[]);
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Removed);
    }

    /// A namespace we could not read must never render as deletions:
    /// that is the failure mode partial discovery would otherwise create.
    #[test]
    fn incomplete_kind_does_not_report_removals() {
        let previous = vec![vm("vm-1", "Standard_D4s_v5"), vm("vm-2", "Standard_D4s_v5")];
        let diff = diff_resources(&previous, &[], &["virtual_machine".to_string()]);
        assert_eq!(
            diff.count(ChangeKind::Removed),
            0,
            "unreadable kind must not be reported as deleted: {diff:?}"
        );
        assert_eq!(diff.incomplete_kinds, vec!["virtual_machine".to_string()]);
    }

    /// The suppression above is scoped to the named kinds, not a blanket
    /// disable of removal detection.
    #[test]
    fn removals_still_reported_for_complete_kinds() {
        let previous = vec![vm("vm-1", "Standard_D4s_v5"), vm("vm-2", "Standard_D4s_v5")];
        let diff = diff_resources(&previous, &[], &["managed_disk".to_string()]);
        assert_eq!(diff.count(ChangeKind::Removed), 2);
    }

    #[test]
    fn unreadable_extensions_are_not_reported_as_a_change() {
        let mut known = vm("vm-1", "Standard_D4s_v5");
        if let Resource::VirtualMachine(v) = &mut known {
            v.extensions = Some(vec![cloudctl_models::VmExtension {
                name: "CustomScript".into(),
                extension_type: "CustomScriptExtension".into(),
                publisher: "Microsoft.Compute".into(),
                type_handler_version: "1.10".into(),
            }]);
        }
        // Same VM, but this run could not read its extensions.
        let unknown = vm("vm-1", "Standard_D4s_v5");

        let diff = diff_resources(&[known], &[unknown], &[]);
        assert!(
            diff.is_empty(),
            "unknown extensions must not diff as removed: {diff:?}"
        );
    }

    #[test]
    fn detects_vm_size_change() {
        let diff = diff_resources(
            &[vm("vm-1", "Standard_D4s_v5")],
            &[vm("vm-1", "Standard_D8s_v5")],
            &[],
        );
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Modified);
        let change = &diff.entries[0].field_changes[0];
        assert_eq!(change.field, "vm_size");
        assert_eq!(change.old_value.as_deref(), Some("Standard_D4s_v5"));
        assert_eq!(change.new_value.as_deref(), Some("Standard_D8s_v5"));
    }

    #[test]
    fn identical_resources_produce_no_diff() {
        let diff = diff_resources(
            &[vm("vm-1", "Standard_D4s_v5")],
            &[vm("vm-1", "Standard_D4s_v5")],
            &[],
        );
        assert!(diff.is_empty());
    }

    #[test]
    fn output_is_sorted_deterministically() {
        let previous = vec![vm("vm-b", "size"), vm("vm-a", "size")];
        let current = vec![vm("vm-b", "changed"), vm("vm-a", "changed")];
        let diff = diff_resources(&previous, &current, &[]);
        let ids: Vec<&str> = diff
            .entries
            .iter()
            .map(|e| e.resource_id.as_str())
            .collect();
        assert_eq!(ids, vec!["vm-a", "vm-b"]);
    }

    #[test]
    fn resource_id_casing_change_is_not_a_replacement() {
        let diff = diff_resources(
            &[vm(
                "/subscriptions/s/resourceGroups/rg/vm-1",
                "Standard_D4s_v5",
            )],
            &[vm(
                "/subscriptions/s/resourcegroups/rg/vm-1",
                "Standard_D4s_v5",
            )],
            &[],
        );
        assert!(
            diff.is_empty(),
            "casing-only ID change should be a no-op: {diff:?}"
        );
    }

    #[test]
    fn casing_change_still_reports_real_field_changes() {
        let diff = diff_resources(
            &[vm(
                "/subscriptions/s/resourceGroups/rg/vm-1",
                "Standard_D4s_v5",
            )],
            &[vm(
                "/subscriptions/s/resourcegroups/rg/vm-1",
                "Standard_D8s_v5",
            )],
            &[],
        );
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Modified);
    }
}
