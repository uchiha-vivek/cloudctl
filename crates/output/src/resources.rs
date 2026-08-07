//! Renders resource lists (used by `inventory` and `snapshot`).

use cloudctl_core::{OutputFormat, Renderer};
use cloudctl_errors::CloudctlResult;
use cloudctl_models::Resource;
use comfy_table::{presets::UTF8_FULL, Cell, Table};

use crate::format::{to_json, to_yaml};

/// Renders a `Vec<Resource>` as a human table, JSON, or YAML.
#[derive(Debug, Default, Clone, Copy)]
pub struct ResourceRenderer;

impl Renderer<Vec<Resource>> for ResourceRenderer {
    fn render(&self, format: OutputFormat, value: &Vec<Resource>) -> CloudctlResult<String> {
        match format {
            OutputFormat::Json => to_json(value),
            OutputFormat::Yaml => to_yaml(value),
            OutputFormat::Human => Ok(render_table(value)),
        }
    }
}

fn render_table(resources: &[Resource]) -> String {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_header(vec!["Kind", "Name", "Location", "Details", "ID"]);

    for resource in resources {
        let meta = resource.meta();
        table.add_row(vec![
            Cell::new(resource.kind()),
            Cell::new(&meta.name),
            Cell::new(&meta.location),
            Cell::new(summarize(resource)),
            Cell::new(&meta.id),
        ]);
    }

    if resources.is_empty() {
        return "No resources found.".to_string();
    }

    table.to_string()
}

/// A short, kind-specific summary shown in the human table's `Details` column.
fn summarize(resource: &Resource) -> String {
    match resource {
        Resource::VirtualMachine(vm) => format!("size={} os={}", vm.vm_size, vm.os_type),
        Resource::ManagedDisk(d) => format!("size={}GiB sku={}", d.disk_size_gb, d.sku),
        Resource::NetworkInterface(nic) => {
            format!("private_ip={}", nic.private_ip.as_deref().unwrap_or("-"))
        }
        Resource::PublicIp(ip) => format!(
            "{} ip={}",
            ip.allocation_method,
            ip.ip_address.as_deref().unwrap_or("unassigned")
        ),
        Resource::NetworkSecurityGroup(nsg) => format!("{} rule(s)", nsg.rules.len()),
        Resource::VirtualNetwork(vnet) => format!("address_space={}", vnet.address_space.join(",")),
        Resource::Subnet(subnet) => format!("prefix={}", subnet.address_prefix),
        Resource::ManagedIdentity(mi) => mi.identity_type.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cloudctl_models::{ResourceMeta, VirtualMachine};

    fn sample() -> Vec<Resource> {
        vec![Resource::VirtualMachine(VirtualMachine {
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
        })]
    }

    #[test]
    fn json_round_trips_resource_kind() {
        let renderer = ResourceRenderer;
        let rendered = renderer.render(OutputFormat::Json, &sample()).unwrap();
        assert!(rendered.contains("\"virtual_machine\""));
    }

    #[test]
    fn human_table_includes_vm_size() {
        let renderer = ResourceRenderer;
        let rendered = renderer.render(OutputFormat::Human, &sample()).unwrap();
        assert!(rendered.contains("Standard_D4s_v5"));
    }

    #[test]
    fn empty_list_renders_friendly_message() {
        let renderer = ResourceRenderer;
        let rendered = renderer.render(OutputFormat::Human, &vec![]).unwrap();
        assert_eq!(rendered, "No resources found.");
    }
}
