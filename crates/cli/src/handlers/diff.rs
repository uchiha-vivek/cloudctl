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
) -> CloudctlResult<bool> {
    let previous = FileSnapshotRepository.load(&snapshot_file)?;

    let subscription_id = config
        .subscription_id
        .clone()
        .unwrap_or_else(|| previous.metadata.subscription_id.clone());
    let resource_group =
        resource_group_override.unwrap_or_else(|| previous.metadata.resource_group.clone());

    let provider = cloudctl_providers::create_provider("azure")?;
    let scope = DiscoveryScope::resource_group(subscription_id, resource_group);
    let discovery = cloudctl_inventory::discover_inventory(provider.as_ref(), &scope).await?;
    let partial = crate::handlers::report_partial(&discovery, config.strict)?;

    // Union both sides: a kind missing from the *stored* snapshot because
    // that run was partial would otherwise diff as spurious additions once
    // the permission is granted, just as an incomplete live scan would diff
    // as spurious deletions.
    let mut incomplete_kinds = previous.metadata.incomplete_kinds.clone();
    incomplete_kinds.extend(discovery.incomplete_kinds());
    incomplete_kinds.sort();
    incomplete_kinds.dedup();

    let diff =
        cloudctl_diff::diff_resources(&previous.resources, &discovery.resources, &incomplete_kinds);
    let rendered = DiffRenderer.render(config.output_format, &diff)?;
    println!("{rendered}");

    Ok(partial)
}
