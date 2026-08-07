# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-08-07

### Added

- **`cloudctl snapshot <resource-group>`** — discovers every supported Azure
  resource in a resource group and writes a deterministic `snapshot.yaml`.
- **`cloudctl diff <snapshot-file>`** — semantic comparison of the current
  Azure environment against a saved snapshot (added/removed/modified,
  field-level, not textual).
- **`cloudctl inventory`** — lists discovered resources with `--kind`,
  `--name-contains`, and `--tag` filters.
- **`cloudctl graph`** — builds the resource dependency graph and exports it
  as DOT or Mermaid.
- **`cloudctl version`**.
- Azure resource discovery: Virtual Machines (+ extensions), Managed Disks,
  Network Interfaces, Public IPs, Network Security Groups, Virtual Networks,
  Subnets, and user-assigned Managed Identities, including tags.
- Azure Resource Manager client with pagination (`nextLink`), retry/backoff
  on `429`/`5xx`, and immediate (non-retried) `401`/`404` handling.
- Human (table), JSON, and YAML output for resources, diffs, and graphs.
- Provider-agnostic architecture (`cloudctl-core::Provider` trait) so
  additional clouds can be added without touching the CLI, snapshot,
  inventory, diff, graph, or output crates.
- Cargo workspace of 14 focused crates; unit tests across all business
  logic; `wiremock`-based ARM tests for pagination/retry/auth-failure;
  CLI integration tests against the compiled binary.
- GitHub Actions CI (fmt, clippy, nextest, cargo-deny, cargo-audit, Hurl,
  coverage); `Dockerfile` + `docker-compose.yml` for containerized runs.

### Known limitations

- Only Azure is implemented; AWS/GCP/Kubernetes/DigitalOcean/Hetzner
  providers are not yet built (see [docs/roadmap.md](docs/roadmap.md)).
- Hurl test coverage is a starter set, not exhaustive across every
  command × failure mode.
- Only one example scenario (`simple-vm`) is included under `scenarios/`.

[Unreleased]: https://github.com/uchiha-vivek/cloudctl/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/uchiha-vivek/cloudctl/releases/tag/v0.1.0
