# Scenario: simple-vm

The smallest end-to-end environment: one VM with its OS disk, NIC, public
IP, NSG (one inbound rule), VNet, and subnet — wired together the same way
`cloudctl graph` expects.

- **Environment**: `cloudctl_testing::simple_vm_resources()`
  ([source](../../crates/testing/src/lib.rs)) is the single source of
  truth for this scenario's resources, so scenario expectations can never
  drift from what the fixtures actually contain.
- **Expected snapshot**: [`../../tests/fixtures/sample-snapshot.yaml`](../../tests/fixtures/sample-snapshot.yaml),
  generated from this same fixture via
  `cargo run -p cloudctl-testing --example print_sample_snapshot`.
- **Expected diff**: changing `vm_size` from `Standard_D4s_v5` to
  `Standard_D8s_v5` and re-diffing produces exactly one `Modified` entry
  with a `vm_size` field change — see
  `cloudctl-diff`'s `detects_vm_size_change` test for the exact assertion.
- **Expected graph**: `web-1 -> web-1-nic -> default -> vnet-prod`, plus
  `web-1 -> web-1-osdisk` (has_disk) and `web-1-nic -> web-1-ip`
  (uses_public_ip) / `web-1-nic -> web-1-nsg` (protected_by) — see
  `cloudctl-graph`'s tests for the exact edge set.

## Regenerating the fixture snapshot

```bash
cargo run -p cloudctl-testing --example print_sample_snapshot > tests/fixtures/sample-snapshot.yaml
```

## Roadmap

`production`, `multi-region`, `networking`, and `drift` scenarios are
planned but not yet implemented — see [`../../docs/roadmap.md`](../../docs/roadmap.md).
