//! `cloudctl snapshot <resource-group>`

use std::path::PathBuf;

use chrono::Utc;
use cloudctl_config::Config;
use cloudctl_core::{DiscoveryScope, SnapshotRepository};
use cloudctl_errors::CloudctlResult;
use cloudctl_snapshot::FileSnapshotRepository;

pub async fn run(resource_group: String, out: PathBuf, config: &Config) -> CloudctlResult<()> {
    let subscription_id = config.require_subscription_id()?.to_string();
    let provider = cloudctl_providers::create_provider("azure")?;
    let scope = DiscoveryScope::resource_group(subscription_id, resource_group);

    let snapshot = cloudctl_snapshot::generate_snapshot(
        provider.as_ref(),
        &scope,
        env!("CARGO_PKG_VERSION"),
        Utc::now(),
    )
    .await?;

    FileSnapshotRepository.save(&snapshot, &out)?;

    println!(
        "Snapshot of {} resources written to {}",
        snapshot.resources.len(),
        out.display()
    );
    Ok(())
}
