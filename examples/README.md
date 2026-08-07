# Examples

Runnable examples live inside the crate they demonstrate, per Cargo
convention (`crates/<crate>/examples/*.rs`, run via `cargo run -p
<crate> --example <name>`).

- [`crates/testing/examples/print_sample_snapshot.rs`](../crates/testing/examples/print_sample_snapshot.rs) —
  prints the `simple-vm` scenario's snapshot as YAML; regenerates
  [`../tests/fixtures/sample-snapshot.yaml`](../tests/fixtures/sample-snapshot.yaml).

See [`../scenarios/`](../scenarios/) for end-to-end scenario write-ups and
[`../docs/commands.md`](../docs/commands.md) for real CLI invocation examples.
