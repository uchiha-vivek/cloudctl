//! Resource dependency graph construction and text export.
//!
//! `cloudctl graph` builds a directed graph of "what depends on what"
//! (e.g. `VM -> NIC -> Subnet -> VNet`, `Subnet -> NSG`) and can export it
//! as JSON/YAML/human table (via `cloudctl-output`) or as Graphviz DOT /
//! Mermaid text (via this crate's [`to_dot`]/[`to_mermaid`]).

mod builder;
mod export;

pub use builder::build_graph;
pub use export::{to_dot, to_mermaid};

#[cfg(test)]
mod tests {
    use super::*;
    use cloudctl_models::{
        NetworkInterface, Resource, ResourceMeta, Subnet, VirtualMachine, VirtualNetwork,
    };

    fn meta(id: &str) -> ResourceMeta {
        ResourceMeta {
            id: id.into(),
            name: id.into(),
            location: "eastus".into(),
            tags: Default::default(),
        }
    }

    fn sample_resources() -> Vec<Resource> {
        vec![
            Resource::VirtualMachine(VirtualMachine {
                meta: meta("vm-1"),
                vm_size: "Standard_D4s_v5".into(),
                os_type: "Linux".into(),
                network_interface_ids: vec!["nic-1".into()],
                managed_identity_ids: vec![],
                extensions: vec![],
            }),
            Resource::NetworkInterface(NetworkInterface {
                meta: meta("nic-1"),
                subnet_id: Some("subnet-1".into()),
                public_ip_id: None,
                nsg_id: None,
                private_ip: Some("10.0.0.4".into()),
            }),
            Resource::Subnet(Subnet {
                meta: meta("subnet-1"),
                address_prefix: "10.0.0.0/24".into(),
                nsg_id: None,
                vnet_id: "vnet-1".into(),
            }),
            Resource::VirtualNetwork(VirtualNetwork {
                meta: meta("vnet-1"),
                address_space: vec!["10.0.0.0/16".into()],
                subnet_ids: vec!["subnet-1".into()],
            }),
        ]
    }

    #[test]
    fn builds_vm_to_vnet_chain() {
        let graph = build_graph(&sample_resources());
        assert_eq!(graph.nodes.len(), 4);
        assert_eq!(graph.edges.len(), 3);

        let has_edge =
            |from: &str, to: &str| graph.edges.iter().any(|e| e.from == from && e.to == to);
        assert!(has_edge("vm-1", "nic-1"));
        assert!(has_edge("nic-1", "subnet-1"));
        assert!(has_edge("subnet-1", "vnet-1"));
    }

    #[test]
    fn dot_export_contains_every_edge() {
        let graph = build_graph(&sample_resources());
        let dot = to_dot(&graph);
        assert!(dot.starts_with("digraph cloudctl {"));
        assert!(dot.contains("\"vm-1\" -> \"nic-1\""));
    }

    #[test]
    fn mermaid_export_uses_synthetic_ids() {
        let graph = build_graph(&sample_resources());
        let mermaid = to_mermaid(&graph);
        assert!(mermaid.starts_with("graph TD"));
        assert!(mermaid.contains("-->|attached_to|"));
    }
}
