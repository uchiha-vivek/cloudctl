//! `cloudctl diff <snapshot-file>`

use std::path::PathBuf;

use cloudctl_config::Config;
use cloudctl_core::{DiscoveryScope, Renderer, SnapshotRepository};
use cloudctl_errors::CloudctlResult;
use cloudctl_output::DiffRenderer;
use cloudctl_snapshot::FileSnapshotRepository;

pub async fn run(
    snapshot_file: PathBuf,
    resource_group_override: Option<String>,
    config: &Config,
) -> CloudctlResult<()> {
    let previous = FileSnapshotRepository.load(&snapshot_file)?;

    let subscription_id = config
        .subscription_id
        .clone()
        .unwrap_or_else(|| previous.metadata.subscription_id.clone());
    let resource_group =
        resource_group_override.unwrap_or_else(|| previous.metadata.resource_group.clone());

    let provider = cloudctl_providers::create_provider("azure")?;
    let scope = DiscoveryScope::resource_group(subscription_id, resource_group);
    let current = cloudctl_inventory::discover_inventory(provider.as_ref(), &scope).await?;

    let diff = cloudctl_diff::diff_resources(&previous.resources, &current);
    let rendered = DiffRenderer.render(config.output_format, &diff)?;
    println!("{rendered}");

    Ok(())
}
