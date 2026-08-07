//! Snapshot business logic: generating a [`cloudctl_models::Snapshot`] from
//! a live [`cloudctl_core::Provider`], and persisting it to/from disk.

mod generate;
mod repository;

pub use generate::generate_snapshot;
pub use repository::FileSnapshotRepository;
