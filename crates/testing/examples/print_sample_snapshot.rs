//! Prints the `simple-vm` scenario's snapshot as YAML.
//!
//! Regenerates `tests/fixtures/sample-snapshot.yaml`:
//! ```bash
//! cargo run -p cloudctl-testing --example print_sample_snapshot > tests/fixtures/sample-snapshot.yaml
//! ```

fn main() {
    let snapshot = cloudctl_testing::simple_vm_snapshot();
    print!("{}", serde_yaml::to_string(&snapshot).unwrap());
}
