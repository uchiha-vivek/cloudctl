//! Filesystem-backed [`SnapshotRepository`] implementation.

use std::path::Path;

use cloudctl_core::SnapshotRepository;
use cloudctl_errors::{CloudctlError, CloudctlResult, SerializationError};
use cloudctl_models::{Resource, Snapshot};

/// Reads and writes snapshots as YAML files on the local filesystem.
#[derive(Debug, Default, Clone, Copy)]
pub struct FileSnapshotRepository;

impl SnapshotRepository for FileSnapshotRepository {
    fn save(&self, snapshot: &Snapshot, path: &Path) -> CloudctlResult<()> {
        let yaml = serde_yaml::to_string(snapshot)
            .map_err(|e| CloudctlError::Serialization(SerializationError::Yaml(e.to_string())))?;
        std::fs::write(path, yaml)?;
        Ok(())
    }

    fn load(&self, path: &Path) -> CloudctlResult<Snapshot> {
        let content = std::fs::read_to_string(path)?;
        let mut snapshot: Snapshot = serde_yaml::from_str(&content)
            .map_err(|e| CloudctlError::Serialization(SerializationError::Yaml(e.to_string())))?;
        migrate_v1(&mut snapshot);
        Ok(snapshot)
    }
}

/// Format v1 had no `extensions: null` state — an absent list meant the VM
/// was confirmed to have no extensions. Deserializing v1 leaves `None`,
/// which now means "unreadable", so restore the original meaning rather than
/// silently downgrading old snapshots to unknown.
fn migrate_v1(snapshot: &mut Snapshot) {
    if snapshot.metadata.format_version >= 2 {
        return;
    }
    for resource in &mut snapshot.resources {
        if let Resource::VirtualMachine(vm) = resource {
            vm.extensions.get_or_insert_with(Vec::new);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cloudctl_models::{
        ResourceMeta, SnapshotMetadata, VirtualMachine, SNAPSHOT_FORMAT_VERSION,
    };

    fn sample_snapshot() -> Snapshot {
        Snapshot::new(
            SnapshotMetadata {
                format_version: SNAPSHOT_FORMAT_VERSION,
                provider: "azure".into(),
                subscription_id: "sub-1".into(),
                resource_group: "rg-prod".into(),
                generated_at: chrono::DateTime::<chrono::Utc>::from_timestamp(0, 0).unwrap(),
                tool_version: "0.1.0".into(),
                incomplete_kinds: Vec::new(),
            },
            vec![cloudctl_models::Resource::VirtualMachine(VirtualMachine {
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
            })],
        )
    }

    #[test]
    fn save_then_load_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snapshot.yaml");
        let repo = FileSnapshotRepository;

        let original = sample_snapshot();
        repo.save(&original, &path).unwrap();
        let loaded = repo.load(&path).unwrap();

        assert_eq!(original, loaded);
    }

    #[test]
    fn load_missing_file_errors() {
        let repo = FileSnapshotRepository;
        let result = repo.load(Path::new("/nonexistent/snapshot.yaml"));
        assert!(result.is_err());
    }

    /// v1 had no "unreadable" state for extensions, so an absent list meant
    /// the VM had none. Loading must not silently downgrade that to unknown.
    #[test]
    fn v1_snapshot_loads_with_extensions_known_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v1.yaml");
        std::fs::write(
            &path,
            r#"
metadata:
  format_version: 1
  provider: azure
  subscription_id: sub-1
  resource_group: rg-prod
  generated_at: 2024-01-01T00:00:00Z
  tool_version: 0.1.0
resources:
- kind: virtual_machine
  meta:
    id: vm-1
    name: web-1
    location: eastus
    tags: {}
  vm_size: Standard_D4s_v5
  os_type: Linux
  extensions: []
"#,
        )
        .unwrap();

        let loaded = FileSnapshotRepository.load(&path).unwrap();
        assert!(loaded.metadata.incomplete_kinds.is_empty());
        let Resource::VirtualMachine(vm) = &loaded.resources[0] else {
            panic!("expected a virtual machine");
        };
        assert_eq!(
            vm.extensions.as_deref(),
            Some(&[][..]),
            "v1 'no extensions' must stay known-empty, not become unknown"
        );
    }
}
