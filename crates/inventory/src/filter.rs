//! Filtering and grouping over an already-discovered resource list.

use std::collections::BTreeMap;

use cloudctl_models::{canonical_id, Resource};

/// Criteria for narrowing an inventory listing. All set fields must match
/// (logical AND); an unset field matches everything.
#[derive(Debug, Clone, Default)]
pub struct InventoryFilter {
    /// Restrict to a single resource kind, e.g. `"virtual_machine"`.
    pub kind: Option<String>,
    /// Case-insensitive substring match against the resource name.
    pub name_contains: Option<String>,
    /// Require an exact tag key/value match.
    pub tag: Option<(String, String)>,
}

impl InventoryFilter {
    fn matches(&self, resource: &Resource) -> bool {
        if let Some(kind) = &self.kind {
            if resource.kind() != kind {
                return false;
            }
        }
        if let Some(needle) = &self.name_contains {
            if !resource
                .meta()
                .name
                .to_lowercase()
                .contains(&needle.to_lowercase())
            {
                return false;
            }
        }
        if let Some((key, value)) = &self.tag {
            if resource.meta().tags.get(key) != Some(value) {
                return false;
            }
        }
        true
    }
}

/// Apply `filter` to `resources`, preserving order.
pub fn filter_resources(resources: &[Resource], filter: &InventoryFilter) -> Vec<Resource> {
    resources
        .iter()
        .filter(|r| filter.matches(r))
        .cloned()
        .collect()
}

/// Group resources by [`Resource::kind`], each group sorted by resource ID.
pub fn group_by_kind(resources: &[Resource]) -> BTreeMap<&'static str, Vec<Resource>> {
    let mut groups: BTreeMap<&'static str, Vec<Resource>> = BTreeMap::new();
    for resource in resources {
        groups
            .entry(resource.kind())
            .or_default()
            .push(resource.clone());
    }
    for group in groups.values_mut() {
        group.sort_by(|a, b| canonical_id(&a.meta().id).cmp(&canonical_id(&b.meta().id)));
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use cloudctl_models::{ManagedDisk, ResourceMeta, VirtualMachine};

    fn vm(name: &str) -> Resource {
        Resource::VirtualMachine(VirtualMachine {
            meta: ResourceMeta {
                id: format!("vm-{name}"),
                name: name.into(),
                location: "eastus".into(),
                tags: Default::default(),
            },
            vm_size: "Standard_D4s_v5".into(),
            os_type: "Linux".into(),
            network_interface_ids: vec![],
            managed_identity_ids: vec![],
            extensions: vec![],
        })
    }

    fn disk(name: &str) -> Resource {
        Resource::ManagedDisk(ManagedDisk {
            meta: ResourceMeta {
                id: format!("disk-{name}"),
                name: name.into(),
                location: "eastus".into(),
                tags: Default::default(),
            },
            disk_size_gb: 128,
            sku: "Premium_LRS".into(),
            attached_to_vm_id: None,
        })
    }

    #[test]
    fn filters_by_kind() {
        let resources = vec![vm("web-1"), disk("web-1-osdisk")];
        let filter = InventoryFilter {
            kind: Some("virtual_machine".into()),
            ..Default::default()
        };
        let filtered = filter_resources(&resources, &filter);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].kind(), "virtual_machine");
    }

    #[test]
    fn filters_by_name_case_insensitive() {
        let resources = vec![vm("Web-1"), vm("db-1")];
        let filter = InventoryFilter {
            name_contains: Some("web".into()),
            ..Default::default()
        };
        assert_eq!(filter_resources(&resources, &filter).len(), 1);
    }

    #[test]
    fn groups_by_kind() {
        let resources = vec![vm("web-1"), disk("web-1-osdisk")];
        let groups = group_by_kind(&resources);
        assert_eq!(groups.len(), 2);
        assert!(groups.contains_key("virtual_machine"));
        assert!(groups.contains_key("managed_disk"));
    }
}
