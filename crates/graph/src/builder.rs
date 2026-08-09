//! Builds a [`GraphExport`] describing how discovered resources depend on
//! one another, e.g. `VM -> NIC -> Subnet -> VNet` and `Subnet -> NSG`.

use std::collections::HashMap;

use cloudctl_models::{canonical_id, GraphEdge, GraphExport, GraphNode, Resource};
use petgraph::graph::{DiGraph, NodeIndex};

/// Construct the dependency graph for a set of resources.
///
/// Uses `petgraph` internally to build the graph, then flattens it into
/// the plain [`GraphExport`] node/edge lists that `cloudctl-output` and
/// the DOT/Mermaid exporters in this crate operate on. Nodes and edges are
/// sorted so the export is deterministic regardless of input order.
pub fn build_graph(resources: &[Resource]) -> GraphExport {
    let mut graph = DiGraph::<GraphNode, String>::new();
    let mut index_by_id: HashMap<String, NodeIndex> = HashMap::new();

    for resource in resources {
        let meta = resource.meta();
        let index = graph.add_node(GraphNode {
            id: meta.id.clone(),
            label: meta.name.clone(),
            kind: resource.kind().to_string(),
        });
        index_by_id.insert(canonical_id(&meta.id), index);
    }

    for resource in resources {
        add_dependency_edges(&mut graph, &index_by_id, resource);
    }

    let mut nodes: Vec<GraphNode> = graph.node_weights().cloned().collect();
    nodes.sort_by(|a, b| canonical_id(&a.id).cmp(&canonical_id(&b.id)));

    let mut edges: Vec<GraphEdge> = graph
        .edge_indices()
        .map(|edge_index| {
            let (from_index, to_index) = graph.edge_endpoints(edge_index).unwrap();
            GraphEdge {
                from: graph[from_index].id.clone(),
                to: graph[to_index].id.clone(),
                relationship: graph[edge_index].clone(),
            }
        })
        .collect();
    edges.sort_by(|a, b| {
        (canonical_id(&a.from), canonical_id(&a.to), &a.relationship).cmp(&(
            canonical_id(&b.from),
            canonical_id(&b.to),
            &b.relationship,
        ))
    });

    GraphExport { nodes, edges }
}

fn add_edge(
    graph: &mut DiGraph<GraphNode, String>,
    index_by_id: &HashMap<String, NodeIndex>,
    from: &str,
    to: &str,
    relationship: &str,
) {
    if let (Some(&from_index), Some(&to_index)) = (
        index_by_id.get(&canonical_id(from)),
        index_by_id.get(&canonical_id(to)),
    ) {
        graph.add_edge(from_index, to_index, relationship.to_string());
    }
}

fn add_dependency_edges(
    graph: &mut DiGraph<GraphNode, String>,
    index_by_id: &HashMap<String, NodeIndex>,
    resource: &Resource,
) {
    match resource {
        Resource::VirtualMachine(vm) => {
            for nic_id in &vm.network_interface_ids {
                add_edge(graph, index_by_id, &vm.meta.id, nic_id, "attached_to");
            }
            for identity_id in &vm.managed_identity_ids {
                add_edge(
                    graph,
                    index_by_id,
                    &vm.meta.id,
                    identity_id,
                    "uses_identity",
                );
            }
        }
        Resource::ManagedDisk(disk) => {
            if let Some(vm_id) = &disk.attached_to_vm_id {
                add_edge(graph, index_by_id, vm_id, &disk.meta.id, "has_disk");
            }
        }
        Resource::NetworkInterface(nic) => {
            if let Some(subnet_id) = &nic.subnet_id {
                add_edge(graph, index_by_id, &nic.meta.id, subnet_id, "member_of");
            }
            if let Some(public_ip_id) = &nic.public_ip_id {
                add_edge(
                    graph,
                    index_by_id,
                    &nic.meta.id,
                    public_ip_id,
                    "uses_public_ip",
                );
            }
            if let Some(nsg_id) = &nic.nsg_id {
                add_edge(graph, index_by_id, &nic.meta.id, nsg_id, "protected_by");
            }
        }
        Resource::Subnet(subnet) => {
            add_edge(
                graph,
                index_by_id,
                &subnet.meta.id,
                &subnet.vnet_id,
                "member_of",
            );
            if let Some(nsg_id) = &subnet.nsg_id {
                add_edge(graph, index_by_id, &subnet.meta.id, nsg_id, "protected_by");
            }
        }
        Resource::PublicIp(_)
        | Resource::NetworkSecurityGroup(_)
        | Resource::VirtualNetwork(_)
        | Resource::ManagedIdentity(_) => {
            // Leaf nodes in the dependency chain: referenced by others above,
            // but do not themselves reference anything.
        }
    }
}
