# Roadmap

## Phase 1 — Azure Environment Snapshot Manager (current)

- [x] `snapshot`, `diff`, `inventory`, `graph`, `version` commands
- [x] Azure discovery: VMs, disks, NICs, public IPs, NSGs, VNets, subnets,
      managed identities, VM extensions, tags
- [x] Deterministic `snapshot.yaml`
- [x] Semantic diff engine (field-level, not textual)
- [x] Dependency graph with DOT/Mermaid export
- [x] Human/JSON/YAML output
- [x] Unit tests across every crate; `wiremock`-based ARM tests (pagination,
      retry, auth failure) in `provider-azure`
- [ ] Full Hurl/scenario coverage for every command × failure mode
      (happy path, unauthorized, not found, invalid args, server failure) —
      starter examples exist under `tests/hurl/`; expanding to full
      coverage is in progress.
- [ ] `cargo-deny`/`cargo-audit`/coverage wired into CI (workflow exists;
      tightening thresholds is ongoing)
- [x] Release pipeline: tag-triggered cross-platform binaries (Linux
      x86_64/ARM64 static musl, macOS Intel/Apple Silicon, Windows
      x64/ARM64) with checksums, plus `install.sh`/`install.ps1`
- [ ] Enable the opt-in distribution channels by adding their secrets:
      crates.io (`CARGO_REGISTRY_TOKEN`), Homebrew (`HOMEBREW_TAP_TOKEN`
      plus a tap repo), Winget (`WINGET_TOKEN` plus a `winget-pkgs` fork) —
      see [contributing.md](contributing.md#cutting-a-release)

## Phase 2 — Multi-cloud

- [ ] AWS provider (`provider-aws`)
- [ ] GCP provider (`provider-gcp`)
- [ ] Kubernetes provider (`provider-k8s`)
- [ ] DigitalOcean provider (`provider-digitalocean`)
- [ ] Hetzner provider (`provider-hetzner`)
- [ ] `--provider` flag / auto-detection for `cli`

## Phase 3 — Beyond snapshots

- [ ] Continuous drift detection (scheduled `diff` + alerting)
- [ ] Resource relationship graph across providers (multi-cloud graph)
- [ ] Terraform/Bicep state cross-referencing
- [ ] Historical snapshot storage (S3/Blob-backed snapshot repository,
      implementing the same `SnapshotRepository` trait as the local file one)
