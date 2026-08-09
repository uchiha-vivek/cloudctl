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
            extensions: vec![],
        })
    }

    #[test]
    fn detects_added_resource() {
        let diff = diff_resources(&[], &[vm("vm-1", "Standard_D4s_v5")]);
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Added);
    }

    #[test]
    fn detects_removed_resource() {
        let diff = diff_resources(&[vm("vm-1", "Standard_D4s_v5")], &[]);
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Removed);
    }

    #[test]
    fn detects_vm_size_change() {
        let diff = diff_resources(
            &[vm("vm-1", "Standard_D4s_v5")],
            &[vm("vm-1", "Standard_D8s_v5")],
        );
        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Modified);
        let change = &diff.entries[0].field_changes[0];
        assert_eq!(change.field, "vm_size");
        assert_eq!(change.old_value.as_deref(), Some("Standard_D4s_v5"));
        assert_eq!(change.new_value.as_deref(), Some("Standard_D8s_v5"));
    }

    #[test]
    fn resource_ids_match_case_insensitively() {
        let previous = vm(
            "/subscriptions/ABC/resourceGroups/RG/providers/Microsoft.Compute/virtualMachines/vm-1",
            "Standard_D4s_v5",
        );
        let current = vm(
            "/subscriptions/abc/resourcegroups/rg/providers/microsoft.compute/virtualmachines/vm-1",
            "Standard_D4s_v5",
        );

        let diff = diff_resources(&[previous], &[current]);

        assert!(diff.is_empty());
    }

    #[test]
    fn case_only_resource_id_change_does_not_hide_field_changes() {
        let previous = vm(
            "/subscriptions/ABC/resourceGroups/RG/providers/Microsoft.Compute/virtualMachines/vm-1",
            "Standard_D4s_v5",
        );
        let current = vm(
            "/subscriptions/abc/resourcegroups/rg/providers/microsoft.compute/virtualmachines/vm-1",
            "Standard_D8s_v5",
        );

        let current_id = current.meta().id.clone();
        let diff = diff_resources(&[previous], &[current]);

        assert_eq!(diff.entries.len(), 1);
        assert_eq!(diff.entries[0].change, ChangeKind::Modified);
        assert_eq!(diff.entries[0].resource_id, current_id);
    }

    #[test]
    fn identical_resources_produce_no_diff() {
        let diff = diff_resources(
            &[vm("vm-1", "Standard_D4s_v5")],
            &[vm("vm-1", "Standard_D4s_v5")],
        );
        assert!(diff.is_empty());
    }

    #[test]
    fn output_is_sorted_deterministically() {
        let previous = vec![vm("vm-b", "size"), vm("vm-a", "size")];
        let current = vec![vm("vm-b", "changed"), vm("vm-a", "changed")];
        let diff = diff_resources(&previous, &current);
        let ids: Vec<&str> = diff
            .entries
            .iter()
            .map(|e| e.resource_id.as_str())
            .collect();
        assert_eq!(ids, vec!["vm-a", "vm-b"]);
    }
}
