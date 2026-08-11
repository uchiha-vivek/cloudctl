//! Snapshot generation: drives discovery through [`Provider`] and packages
//! the result into a deterministic [`Snapshot`].

use chrono::{DateTime, Utc};
use cloudctl_core::{DiscoveryScope, Provider};
use cloudctl_errors::CloudctlResult;
use cloudctl_models::{Snapshot, SnapshotMetadata, SNAPSHOT_FORMAT_VERSION};

/// Discover every resource in `scope` and package it as a [`Snapshot`].
///
/// `generated_at` is injected by the caller (rather than read from the
/// system clock here) so snapshot generation stays deterministic and
/// testable.
pub async fn generate_snapshot(
    provider: &dyn Provider,
    scope: &DiscoveryScope,
    tool_version: &str,
    generated_at: DateTime<Utc>,
) -> CloudctlResult<Snapshot> {
    let discovery = provider.discover(scope).await?;

    let metadata = SnapshotMetadata {
        format_version: SNAPSHOT_FORMAT_VERSION,
        provider: provider.name().to_string(),
        subscription_id: scope.subscription_id.clone(),
        resource_group: scope.resource_group.clone().unwrap_or_default(),
        generated_at,
        tool_version: tool_version.to_string(),
        // Persisted, not just warned about: a snapshot that silently omits a
        // kind would make every future `diff` against it report phantom
        // additions once the permission is granted.
        incomplete_kinds: discovery.incomplete_kinds(),
    };

    Ok(Snapshot::new(metadata, discovery.resources))
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use cloudctl_core::Discovery;
    use cloudctl_models::{Resource, ResourceMeta, VirtualMachine};

    struct FakeProvider;

    #[async_trait]
    impl Provider for FakeProvider {
        fn name(&self) -> &'static str {
            "fake"
        }

        async fn discover(&self, _scope: &DiscoveryScope) -> CloudctlResult<Discovery> {
            Ok(Discovery::complete(vec![Resource::VirtualMachine(
                VirtualMachine {
                    meta: ResourceMeta {
                        id: "vm-1".into(),
                        name: "web-1".into(),
                        location: "eastus".into(),
                        tags: Default::default(),
                    },
                    vm_size: "Standard_D4s_v5".into(),
                    os_type: "Linux".into(),
                    network_interface_ids: vec![],
                    managed_identity_ids: vec![],
                    extensions: None,
                },
            )]))
        }
    }

    #[tokio::test]
    async fn generates_snapshot_with_metadata() {
        let scope = DiscoveryScope::resource_group("sub-1", "rg-prod");
        let now = DateTime::<Utc>::from_timestamp(0, 0).unwrap();
        let snapshot = generate_snapshot(&FakeProvider, &scope, "0.1.0", now)
            .await
            .unwrap();

        assert_eq!(snapshot.metadata.provider, "fake");
        assert_eq!(snapshot.metadata.subscription_id, "sub-1");
        assert_eq!(snapshot.metadata.resource_group, "rg-prod");
        assert_eq!(snapshot.resources.len(), 1);
    }
}
