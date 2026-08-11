//! Per-resource-kind field comparison.
//!
//! Each function returns the semantically meaningful [`FieldChange`]s
//! between two resources of the *same* kind — never a raw structural
//! diff, so that (for example) reordering a VM's network interface list
//! without changing its members produces no noise.

use std::collections::BTreeSet;

use cloudctl_models::{canonical_id, FieldChange, Resource, ResourceMeta};

fn push(changes: &mut Vec<FieldChange>, field: &str, old: Option<String>, new: Option<String>) {
    if old != new {
        changes.push(FieldChange {
            field: field.to_string(),
            old_value: old,
            new_value: new,
        });
    }
}

fn diff_tags(changes: &mut Vec<FieldChange>, old: &ResourceMeta, new: &ResourceMeta) {
    let keys: BTreeSet<&String> = old.tags.keys().chain(new.tags.keys()).collect();
    for key in keys {
        let old_val = old.tags.get(key).cloned();
        let new_val = new.tags.get(key).cloned();
        if old_val != new_val {
            push(changes, &format!("tags.{key}"), old_val, new_val);
        }
    }
}

fn diff_string_list(changes: &mut Vec<FieldChange>, field: &str, old: &[String], new: &[String]) {
    let old_set: BTreeSet<&String> = old.iter().collect();
    let new_set: BTreeSet<&String> = new.iter().collect();
    if old_set != new_set {
        push(changes, field, Some(old.join(",")), Some(new.join(",")));
    }
}

/// Like [`push`], but for fields holding a provider resource ID: compares
/// canonically, reports the raw values.
fn push_id(changes: &mut Vec<FieldChange>, field: &str, old: Option<String>, new: Option<String>) {
    let unchanged = match (&old, &new) {
        (Some(o), Some(n)) => canonical_id(o) == canonical_id(n),
        (None, None) => true,
        _ => false,
    };
    if !unchanged {
        changes.push(FieldChange {
            field: field.to_string(),
            old_value: old,
            new_value: new,
        });
    }
}

/// Like [`diff_string_list`], but membership is compared canonically.
fn diff_id_list(changes: &mut Vec<FieldChange>, field: &str, old: &[String], new: &[String]) {
    let old_set: BTreeSet<String> = old.iter().map(|s| canonical_id(s)).collect();
    let new_set: BTreeSet<String> = new.iter().map(|s| canonical_id(s)).collect();
    if old_set != new_set {
        push(changes, field, Some(old.join(",")), Some(new.join(",")));
    }
}

/// Compare two resources believed to represent the same underlying
/// resource ID. Returns an empty vec if the same-kind resources are
/// semantically identical.
///
/// Returns `None` if `old` and `new` are different [`Resource`] kinds
/// (the caller treats that as a remove+add instead of a modification).
pub fn diff_resource(old: &Resource, new: &Resource) -> Option<Vec<FieldChange>> {
    let mut changes = Vec::new();

    match (old, new) {
        (Resource::VirtualMachine(o), Resource::VirtualMachine(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            push(
                &mut changes,
                "vm_size",
                Some(o.vm_size.clone()),
                Some(n.vm_size.clone()),
            );
            push(
                &mut changes,
                "os_type",
                Some(o.os_type.clone()),
                Some(n.os_type.clone()),
            );
            diff_id_list(
                &mut changes,
                "network_interface_ids",
                &o.network_interface_ids,
                &n.network_interface_ids,
            );
            diff_id_list(
                &mut changes,
                "managed_identity_ids",
                &o.managed_identity_ids,
                &n.managed_identity_ids,
            );
            // Only comparable when both sides are known. `None` means the
            // extensions endpoint was unreadable, and treating that as an
            // empty list would report every extension as removed.
            if let (Some(old_exts), Some(new_exts)) = (&o.extensions, &n.extensions) {
                let old_ext: BTreeSet<&String> = old_exts.iter().map(|e| &e.name).collect();
                let new_ext: BTreeSet<&String> = new_exts.iter().map(|e| &e.name).collect();
                if old_ext != new_ext {
                    let join = |set: &BTreeSet<&String>| {
                        set.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(",")
                    };
                    push(
                        &mut changes,
                        "extensions",
                        Some(join(&old_ext)),
                        Some(join(&new_ext)),
                    );
                }
            }
        }
        (Resource::ManagedDisk(o), Resource::ManagedDisk(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            push(
                &mut changes,
                "disk_size_gb",
                Some(o.disk_size_gb.to_string()),
                Some(n.disk_size_gb.to_string()),
            );
            push(
                &mut changes,
                "sku",
                Some(o.sku.clone()),
                Some(n.sku.clone()),
            );
            push_id(
                &mut changes,
                "attached_to_vm_id",
                o.attached_to_vm_id.clone(),
                n.attached_to_vm_id.clone(),
            );
        }
        (Resource::NetworkInterface(o), Resource::NetworkInterface(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            push_id(
                &mut changes,
                "subnet_id",
                o.subnet_id.clone(),
                n.subnet_id.clone(),
            );
            push_id(
                &mut changes,
                "public_ip_id",
                o.public_ip_id.clone(),
                n.public_ip_id.clone(),
            );
            push_id(&mut changes, "nsg_id", o.nsg_id.clone(), n.nsg_id.clone());
            push(
                &mut changes,
                "private_ip",
                o.private_ip.clone(),
                n.private_ip.clone(),
            );
        }
        (Resource::PublicIp(o), Resource::PublicIp(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            push(
                &mut changes,
                "allocation_method",
                Some(o.allocation_method.clone()),
                Some(n.allocation_method.clone()),
            );
            push(
                &mut changes,
                "ip_address",
                o.ip_address.clone(),
                n.ip_address.clone(),
            );
        }
        (Resource::NetworkSecurityGroup(o), Resource::NetworkSecurityGroup(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            let old_rules: std::collections::BTreeMap<_, _> =
                o.rules.iter().map(|r| (r.name.clone(), r)).collect();
            let new_rules: std::collections::BTreeMap<_, _> =
                n.rules.iter().map(|r| (r.name.clone(), r)).collect();
            let names: BTreeSet<&String> = old_rules.keys().chain(new_rules.keys()).collect();
            for name in names {
                match (old_rules.get(name), new_rules.get(name)) {
                    (Some(o), Some(n)) => {
                        push(
                            &mut changes,
                            &format!("rules[{name}].destination_port_range"),
                            Some(o.destination_port_range.clone()),
                            Some(n.destination_port_range.clone()),
                        );
                        push(
                            &mut changes,
                            &format!("rules[{name}].access"),
                            Some(o.access.clone()),
                            Some(n.access.clone()),
                        );
                        push(
                            &mut changes,
                            &format!("rules[{name}].source"),
                            Some(o.source.clone()),
                            Some(n.source.clone()),
                        );
                    }
                    (None, Some(n)) => push(
                        &mut changes,
                        &format!("rules[{name}]"),
                        None,
                        Some(format!(
                            "{} {} {}",
                            n.direction, n.access, n.destination_port_range
                        )),
                    ),
                    (Some(o), None) => push(
                        &mut changes,
                        &format!("rules[{name}]"),
                        Some(format!(
                            "{} {} {}",
                            o.direction, o.access, o.destination_port_range
                        )),
                        None,
                    ),
                    (None, None) => unreachable!(),
                }
            }
        }
        (Resource::VirtualNetwork(o), Resource::VirtualNetwork(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            diff_string_list(
                &mut changes,
                "address_space",
                &o.address_space,
                &n.address_space,
            );
            diff_id_list(&mut changes, "subnet_ids", &o.subnet_ids, &n.subnet_ids);
        }
        (Resource::Subnet(o), Resource::Subnet(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            push(
                &mut changes,
                "address_prefix",
                Some(o.address_prefix.clone()),
                Some(n.address_prefix.clone()),
            );
            push_id(&mut changes, "nsg_id", o.nsg_id.clone(), n.nsg_id.clone());
        }
        (Resource::ManagedIdentity(o), Resource::ManagedIdentity(n)) => {
            diff_tags(&mut changes, &o.meta, &n.meta);
            push(
                &mut changes,
                "identity_type",
                Some(o.identity_type.clone()),
                Some(n.identity_type.clone()),
            );
            push_id(
                &mut changes,
                "principal_id",
                o.principal_id.clone(),
                n.principal_id.clone(),
            );
        }
        _ => return None,
    }

    Some(changes)
}
