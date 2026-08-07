//! Persistence abstraction for snapshot files.

use std::path::Path;

use cloudctl_errors::CloudctlResult;
use cloudctl_models::Snapshot;

/// Reads and writes [`Snapshot`] files.
///
/// Kept as a trait (rather than free functions in `cloudctl-snapshot`) so
/// the snapshot business logic can be unit tested against an in-memory
/// implementation instead of touching the filesystem.
pub trait SnapshotRepository {
    /// Persist `snapshot` to `path`.
    fn save(&self, snapshot: &Snapshot, path: &Path) -> CloudctlResult<()>;

    /// Load a snapshot previously written by [`SnapshotRepository::save`].
    fn load(&self, path: &Path) -> CloudctlResult<Snapshot>;
}
