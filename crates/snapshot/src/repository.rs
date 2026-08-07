//! Filesystem-backed [`SnapshotRepository`] implementation.

use std::path::Path;

use cloudctl_core::SnapshotRepository;
use cloudctl_errors::{CloudctlError, CloudctlResult, SerializationError};
use cloudctl_models::Snapshot;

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
        serde_yaml::from_str(&content)
            .map_err(|e| CloudctlError::Serialization(SerializationError::Yaml(e.to_string())))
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
                extensions: vec![],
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
}
