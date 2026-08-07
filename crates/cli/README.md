# cloudctl-cli

The `cloudctl` binary. Argument parsing (`src/cli.rs`, `clap`) and thin
per-command orchestration (`src/handlers/`) only — every handler calls
into a `cloudctl-*` business-logic crate and prints the result; none of
them contain discovery, diffing, or rendering logic themselves.

See [`../../docs/commands.md`](../../docs/commands.md) for full CLI usage.
