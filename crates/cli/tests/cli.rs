//! End-to-end CLI invocation tests. These exercise the real compiled
//! `cloudctl` binary (via `CARGO_BIN_EXE_cloudctl`) for behavior that
//! needs no network access: argument parsing, `version`, and the
//! "missing subscription" error path.

use std::process::Command;

fn cloudctl() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cloudctl"))
}

#[test]
fn version_prints_the_crate_version() {
    let output = cloudctl().arg("version").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn inventory_without_subscription_fails_with_a_clear_error() {
    let output = cloudctl()
        .env_remove("CLOUDCTL_SUBSCRIPTION_ID")
        .env_remove("AZURE_SUBSCRIPTION_ID")
        .arg("inventory")
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("subscription"));
}

#[test]
fn diff_with_missing_snapshot_file_fails_with_a_clear_error() {
    let output = cloudctl()
        .args(["diff", "/nonexistent/snapshot.yaml"])
        .output()
        .unwrap();

    assert!(!output.status.success());
}

#[test]
fn invalid_output_format_is_rejected() {
    let output = cloudctl()
        .args(["--output", "xml", "version"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("xml"));
}
