//! Command handlers: thin orchestration over `cloudctl-*` business-logic
//! crates. No discovery, diffing, or rendering logic lives here — only
//! wiring (resolve scope, call a crate, print the result).

pub mod diff;
pub mod graph;
pub mod inventory;
pub mod snapshot;
pub mod version;

use cloudctl_core::Discovery;
use cloudctl_errors::{CloudctlError, CloudctlResult};

/// Report any namespaces discovery could not enumerate.
///
/// Warnings go to **stderr** so `--json` output on stdout stays pipeable.
/// Returns `true` when the run was partial, which `main` turns into a
/// distinct exit code; under `--strict` a partial run is an error instead.
pub fn report_partial(discovery: &Discovery, strict: bool) -> CloudctlResult<bool> {
    if !discovery.is_partial() {
        return Ok(false);
    }

    for failure in &discovery.failures {
        eprintln!(
            "warning: could not read {}: {}",
            failure.target, failure.reason
        );
    }
    eprintln!(
        "warning: results are incomplete for: {}",
        discovery.incomplete_kinds().join(", ")
    );

    if strict {
        return Err(CloudctlError::provider(
            "azure",
            "discovery was incomplete and --strict was set",
        ));
    }

    Ok(true)
}
