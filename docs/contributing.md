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

## Cutting a release

Releases are driven entirely by a tag push. `.github/workflows/release.yml`
builds, packages, and publishes; nothing is uploaded by hand.

1. Bump `workspace.package.version` in `Cargo.toml`, and the matching
   `version = "..."` on every internal crate in `[workspace.dependencies]`.
   The two must agree or `cargo publish` resolves the wrong versions.
2. Move the `[Unreleased]` entries in `CHANGELOG.md` under the new version.
3. Optionally write `.github/releases/vX.Y.Z.md`. If absent, the workflow
   falls back to that version's `CHANGELOG.md` section for the release body.
4. Commit, then tag and push:

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

The workflow refuses to build if the tag and `Cargo.toml` disagree, so a
mismatch costs seconds rather than a full matrix run. A tag with a suffix
(`v1.0.0-rc.1`) ships as a GitHub prerelease and skips the crates.io,
Homebrew, and Winget steps.

To exercise packaging without consuming a version number, run the workflow
manually (`workflow_dispatch`): it builds and uploads every archive as a
workflow artifact but never creates a Release.

### Distribution channels

Binaries and `SHA256SUMS` are always attached to the GitHub Release. The
other three channels activate only once their secret exists, so the release
succeeds without them:

| Channel | Secret | Also required |
|---|---|---|
| crates.io | `CARGO_REGISTRY_TOKEN` | — |
| Homebrew | `HOMEBREW_TAP_TOKEN` | a `homebrew-cloudctl` tap repo |
| Winget | `WINGET_TOKEN` | a fork of `microsoft/winget-pkgs` |
