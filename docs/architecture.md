# Architecture

`cloudctl` is a Cargo workspace of small, single-responsibility crates. The
guiding rule: **business logic never imports a cloud SDK, and CLI handlers
never contain business logic.**

```
crates/
├── cli              binary — argument parsing + orchestration only
├── core             traits: Provider, CredentialProvider, SnapshotRepository, Renderer
├── models           pure serde data structures (Resource, Snapshot, DiffResult, GraphExport)
├── errors           thiserror-based CloudctlError
├── config           resolves subscription/output settings from CLI flags + env
├── logging          tracing-subscriber setup
├── snapshot         generates and persists snapshot.yaml
├── inventory        discovery orchestration + filtering/grouping
├── diff             semantic (not textual) comparison of two resource sets
├── graph            dependency graph construction + DOT/Mermaid export
├── output           human/JSON/YAML rendering
├── providers        registry: constructs a Provider by name
├── provider-azure    Azure Resource Manager implementation of Provider
├── auth             Azure credential chain (wraps azure_identity)
└── testing          shared fixtures used by other crates' test suites
```

## The provider seam

Everything above the dashed line below is 100% cloud-agnostic. Everything
below it is Azure-specific and lives in exactly one crate.

```
cli, snapshot, inventory, diff, graph, output   (cloud-agnostic)
------------------------------------------------------------------
core::Provider trait                             (the seam)
------------------------------------------------------------------
provider-azure, auth                             (Azure-specific)
```

Adding AWS, GCP, Kubernetes, DigitalOcean, or Hetzner means:

1. A new `provider-<name>` crate implementing `core::Provider`.
2. One new match arm in `crates/providers/src/lib.rs`.
3. Zero changes to `cli`, `snapshot`, `inventory`, `diff`, `graph`, or `output`.

See [providers.md](providers.md) for details on the `Provider` contract.

## Data flow

```
                       ┌────────────────┐
                       │  provider-azure │  (ARM REST, auth, pagination, retry)
                       └───────┬────────┘
                               │ Vec<Resource>
                               ▼
        ┌──────────────────────────────────────────┐
        │        core::Provider::discover()         │
        └──────────────────────────────────────────┘
           │                 │                │
           ▼                 ▼                ▼
     cloudctl-snapshot  cloudctl-inventory  cloudctl-graph
           │                 │                │
           ▼                 │                ▼
     snapshot.yaml           │           GraphExport
           │                 │                │
           ▼                 ▼                ▼
                     cloudctl-diff      cloudctl-output
                       (semantic)     (human/json/yaml)
```

## Why traits instead of generics/features

`Provider`, `CredentialProvider`, `SnapshotRepository`, and `Renderer` are
plain trait objects (`dyn Trait`), not generic type parameters or Cargo
feature flags. This keeps:

- **Compile times** reasonable — no per-provider monomorphization explosion.
- **Runtime provider selection** possible — `cloudctl --provider aws ...` in
  the future can select a provider without recompiling.
- **Testing** simple — every crate above the seam is unit-testable against
  a fake `Provider`/`CredentialProvider` with no network or mock server.

## Determinism

`Resource::sort_key()` (kind, then ID) is the single sort order used
everywhere a resource list is persisted or displayed. `Snapshot::new`
sorts on construction, so two snapshots of an unchanged environment
serialize to byte-identical YAML — required for `diff` to be meaningful
and for snapshots to be diffable with `git diff`.
