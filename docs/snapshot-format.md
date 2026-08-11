# Snapshot format

A snapshot is a single YAML file (`snapshot.yaml` by default) capturing
every discovered resource in a scope at a point in time.

```yaml
metadata:
  format_version: 2
  provider: azure
  subscription_id: sub-1
  resource_group: rg-prod
  generated_at: 2024-01-01T00:00:00Z
  tool_version: 0.1.0
  incomplete_kinds: []
resources:
  - kind: managed_disk
    meta:
      id: /subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/disks/web-1-osdisk
      name: web-1-osdisk
      location: eastus
      tags: {}
    disk_size_gb: 128
    sku: Premium_LRS
    attached_to_vm_id: /subscriptions/sub-1/.../virtualMachines/web-1
  - kind: virtual_machine
    meta:
      id: /subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines/web-1
      name: web-1
      location: eastus
      tags: {}
    vm_size: Standard_D4s_v5
    os_type: Linux
    network_interface_ids: [...]
    managed_identity_ids: []
    extensions: []
```

See [`tests/fixtures/sample-snapshot.yaml`](../tests/fixtures/sample-snapshot.yaml)
for a complete example covering every resource kind.

## Partial snapshots

Cloud permissions are granted per-namespace, so a credential may be able to
read VMs and networks but not managed identities. Discovery reports what it
could read rather than failing the whole run, and records the gaps:

- **`metadata.incomplete_kinds`** lists resource kinds that could not be
  fully enumerated. Empty means a complete scan. `cloudctl diff` suppresses
  *removal* detection for these kinds — absence cannot be distinguished from
  unreadability, so reporting them as deleted would be a fabrication.
- **`extensions: null`** on a virtual machine means the extensions endpoint
  was unreadable for that VM, as opposed to `extensions: []`, which means it
  was confirmed to have none. The diff engine skips the field entirely when
  either side is `null`.

Commands exit `2` when results are partial (`0` clean, `1` hard failure), and
`--strict` turns any partial run into an error instead.

## Determinism

Two guarantees make snapshots diffable and git-friendly:

1. **Stable ordering.** Resources are always sorted by `(kind, id)` —
   never by discovery/API response order. See
   [`Resource::sort_key`](../crates/models/src/resource.rs) and
   [`Snapshot::new`](../crates/models/src/snapshot.rs).
2. **Stable tag ordering.** `tags` is a `BTreeMap`, not a `HashMap`, so key
   order never depends on hashing.

Given the same environment, `cloudctl snapshot` always produces
byte-identical output (`generated_at` aside).

## Versioning

`metadata.format_version` is the snapshot file format's own version,
independent of the `cloudctl` binary version (`metadata.tool_version`).
Bump `SNAPSHOT_FORMAT_VERSION` in
[`crates/models/src/snapshot.rs`](../crates/models/src/snapshot.rs) only
for backwards-incompatible changes to this file's shape.

| Version | Change |
|---------|--------|
| 1       | Initial format. |
| 2       | Added `metadata.incomplete_kinds`; a VM's `extensions` became nullable to distinguish "unreadable" from "none". |

v1 files still load: `FileSnapshotRepository::load` migrates them, restoring
`extensions: []` (v1 had no unreadable state, so an absent list meant none).

## Adding a new resource kind

1. Add a struct to [`crates/models/src/resource.rs`](../crates/models/src/resource.rs)
   and a variant to the `Resource` enum.
2. Add a match arm to `Resource::meta()` and `Resource::kind()`.
3. Teach `provider-azure` (or whichever provider) how to discover and map
   it (`dto.rs` + `mapping.rs` + `resources.rs`).
4. Diff/graph/output pick it up automatically for JSON/YAML; add a
   kind-specific case to `cloudctl-diff`'s field comparison and
   `cloudctl-output`'s human table summary if it needs bespoke handling.
