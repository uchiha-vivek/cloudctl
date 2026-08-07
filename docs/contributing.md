# Contributing

## Workflow

For every feature: design → write tests → implement → refactor → update
docs. One focused change per commit; don't mix unrelated features.

## Coding standards

- Rust edition 2021 (workspace-wide via `[workspace.package]`).
- No `unwrap()`/`expect()` in non-test code paths; return `CloudctlResult<T>`.
- Prefer iterators over manual loops where it doesn't hurt readability.
- Keep files under ~300 lines; split modules aggressively instead of
  growing one file.
- Every public item gets a doc comment explaining *why*, not restating
  its name.
- No new cloud-provider-specific code outside a `provider-<name>` crate.

## Before opening a PR

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Adding a resource kind or provider

See [snapshot-format.md](snapshot-format.md#adding-a-new-resource-kind) and
[providers.md](providers.md#adding-a-new-provider).

## Commit messages

Focus on *why*, not *what* — the diff already shows what changed.
