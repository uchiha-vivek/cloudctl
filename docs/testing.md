# Testing strategy

## Unit tests

Every crate's business logic is unit tested in place (`#[cfg(test)] mod
tests` next to the code). Highlights:

- `cloudctl-models`: deterministic snapshot ordering/serialization.
- `cloudctl-diff`: added/removed/modified detection, field-level VM/NSG/etc.
  comparisons, deterministic output ordering.
- `cloudctl-graph`: dependency edge construction, DOT/Mermaid export.
- `cloudctl-inventory`: filtering, grouping, discovery ordering (against a
  fake `Provider`).
- `cloudctl-output`: JSON/YAML/human rendering for resources, diffs, and graphs.
- `cloudctl-config`: CLI-flag-over-environment-variable precedence.
- `cloudctl-provider-azure`: DTO → model mapping (exercised end-to-end via
  the `wiremock` tests below).

Run everything:

```bash
cargo test --workspace
```

## Provider (API) tests

`cloudctl` never talks to real Azure in CI. `crates/provider-azure/src/lib.rs`
mounts a `wiremock::MockServer` and points `ArmClient` at it
(`ArmClient::with_base_url`) to cover:

- successful discovery + DTO mapping (VM with an extension)
- pagination across `nextLink`
- `429` retry-then-succeed (honoring `Retry-After`)
- `401` failing immediately, without retrying

## Integration tests

`crates/cli/tests/cli.rs` runs the actual compiled `cloudctl` binary
(`CARGO_BIN_EXE_cloudctl`) for behavior that needs no network access:
`version`, missing-subscription errors, missing-snapshot-file errors, and
invalid `--output` values.

## Hurl tests

`tests/hurl/{inventory,snapshot,diff,graph}/` hold Hurl scripts that drive
a local mock ARM server (the same shape `provider-azure`'s `wiremock`
tests use) through a full command's HTTP traffic. A starter example
(`tests/hurl/inventory/happy-path.hurl`) is included; see that directory's
README for how to run it and the plan for expanding coverage to every
command's unauthorized/not-found/invalid-argument/server-failure cases.

## Scenario tests

`scenarios/` holds reproducible, named environments (input resources →
expected snapshot → expected diff) used as fixtures for higher-level
tests and documentation. `scenarios/simple-vm/` is the current example;
see [roadmap.md](roadmap.md) for the planned `production`, `multi-region`,
`networking`, and `drift` scenarios.

## CI

`.github/workflows/ci.yml` runs `cargo fmt --check`, `cargo clippy
--all-targets -- -D warnings`, and `cargo test --workspace` on every push
and pull request. See that file for the full job list (including where
`cargo-deny`/`cargo-audit` are wired in).
