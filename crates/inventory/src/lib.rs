//! Resource discovery, filtering, and grouping.
//!
//! This crate never talks to a cloud provider's SDK directly — it drives
//! discovery entirely through [`cloudctl_core::Provider`], so the same
//! filtering/grouping logic works for Azure today and any future provider
//! without changes.

mod filter;

pub use filter::{filter_resources, group_by_kind, InventoryFilter};

use cloudctl_core::{DiscoveryScope, Provider};
use cloudctl_errors::CloudctlResult;
use cloudctl_models::Resource;

/// Discover every resource in `scope` via `provider`, returned in
/// deterministic (kind, then ID) order.
pub async fn discover_inventory(
    provider: &dyn Provider,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let mut resources = provider.discover(scope).await?;
    resources.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    Ok(resources)
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use cloudctl_models::{Resource, ResourceMeta, VirtualMachine};

    struct FakeProvider(Vec<Resource>);

    #[async_trait]
    impl Provider for FakeProvider {
        fn name(&self) -> &'static str {
            "fake"
        }

        async fn discover(&self, _scope: &DiscoveryScope) -> CloudctlResult<Vec<Resource>> {
            Ok(self.0.clone())
        }
    }

    fn vm(id: &str) -> Resource {
        Resource::VirtualMachine(VirtualMachine {
            meta: ResourceMeta {
                id: id.into(),
                name: id.into(),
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

    #[tokio::test]
    async fn discover_inventory_sorts_results() {
        let provider = FakeProvider(vec![vm("vm-b"), vm("vm-a")]);
        let scope = DiscoveryScope::subscription("sub-1");
        let resources = discover_inventory(&provider, &scope).await.unwrap();
        let ids: Vec<&str> = resources.iter().map(|r| r.meta().id.as_str()).collect();
        assert_eq!(ids, vec!["vm-a", "vm-b"]);
    }
}
