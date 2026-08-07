//! Structured logging setup, shared by the CLI entry point.

use tracing_subscriber::EnvFilter;

/// Initialize the global `tracing` subscriber.
///
/// `RUST_LOG` always wins if set; otherwise the level is derived from
/// `--verbose`/`--debug`: neither enables `warn`, `--verbose` enables
/// `info`, and `--debug` enables `debug` for the `cloudctl` crates only.
pub fn init(verbose: bool, debug: bool) {
    let default_level = if debug {
        "cloudctl=debug,warn"
    } else if verbose {
        "cloudctl=info,warn"
    } else {
        "warn"
    };

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(debug)
        .init();
}
