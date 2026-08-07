//! `cloudctl inventory`

use cloudctl_config::Config;
use cloudctl_core::{DiscoveryScope, Renderer};
use cloudctl_errors::CloudctlResult;
use cloudctl_inventory::InventoryFilter;
use cloudctl_output::ResourceRenderer;

pub async fn run(
    resource_group: Option<String>,
    kind: Option<String>,
    name_contains: Option<String>,
    tag: Option<(String, String)>,
    config: &Config,
) -> CloudctlResult<()> {
    let subscription_id = config.require_subscription_id()?.to_string();
    let provider = cloudctl_providers::create_provider("azure")?;
    let scope = match resource_group {
        Some(rg) => DiscoveryScope::resource_group(subscription_id, rg),
        None => DiscoveryScope::subscription(subscription_id),
    };

    let resources = cloudctl_inventory::discover_inventory(provider.as_ref(), &scope).await?;
    let filter = InventoryFilter {
        kind,
        name_contains,
        tag,
    };
    let filtered = cloudctl_inventory::filter_resources(&resources, &filter);

    let rendered = ResourceRenderer.render(config.output_format, &filtered)?;
    println!("{rendered}");

    Ok(())
}
