//! `cloudctl graph`

use cloudctl_config::Config;
use cloudctl_core::{DiscoveryScope, Renderer};
use cloudctl_errors::{CloudctlError, CloudctlResult};
use cloudctl_output::GraphRenderer;

pub async fn run(
    resource_group: Option<String>,
    export: Option<String>,
    config: &Config,
) -> CloudctlResult<bool> {
    let subscription_id = config.require_subscription_id()?.to_string();
    let provider = cloudctl_providers::create_provider("azure")?;
    let scope = match resource_group {
        Some(rg) => DiscoveryScope::resource_group(subscription_id, rg),
        None => DiscoveryScope::subscription(subscription_id),
    };

    let discovery = cloudctl_inventory::discover_inventory(provider.as_ref(), &scope).await?;
    let partial = crate::handlers::report_partial(&discovery, config.strict)?;
    let graph = cloudctl_graph::build_graph(&discovery.resources);

    match export.as_deref() {
        Some("dot") => println!("{}", cloudctl_graph::to_dot(&graph)),
        Some("mermaid") => println!("{}", cloudctl_graph::to_mermaid(&graph)),
        Some(other) => {
            return Err(CloudctlError::InvalidInput(format!(
                "unknown --export format '{other}', expected 'dot' or 'mermaid'"
            )))
        }
        None => {
            let rendered = GraphRenderer.render(config.output_format, &graph)?;
            println!("{rendered}");
        }
    }

    Ok(partial)
}
