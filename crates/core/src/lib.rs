//! Cloud-agnostic traits and abstractions.
//!
//! This crate contains **no** provider-specific code. It defines the seams
//! (`Provider`, `CredentialProvider`, `SnapshotRepository`, `Renderer`) that
//! every other crate programs against, so that adding a new cloud provider
//! (AWS, GCP, Kubernetes, ...) never requires changing `cli`, `snapshot`,
//! `inventory`, `diff`, `graph`, or `output`.

mod credential;
mod provider;
mod renderer;
mod repository;
mod scope;

pub use credential::{AccessToken, CredentialProvider};
pub use provider::{Discovery, DiscoveryFailure, Provider};
pub use renderer::{OutputFormat, Renderer};
pub use repository::SnapshotRepository;
pub use scope::DiscoveryScope;
