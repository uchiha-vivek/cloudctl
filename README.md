## cloudctl

cloudctl is an open-source CLI built in Rust for managing cloud infrastructure through a unified interface.

The project aims to simplify cloud operations by providing fast, composable commands for resource discovery, environment snapshots, configuration drift detection, inventory management, automation, and troubleshooting.

Initially focused on Azure, cloudctl is designed with a provider-based architecture that can be extended to AWS, GCP, Kubernetes, and other cloud platforms.

Docs: [architecture](docs/architecture.md) · [commands](docs/commands.md) · [providers](docs/providers.md) · [snapshot format](docs/snapshot-format.md) · [testing](docs/testing.md) · [roadmap](docs/roadmap.md) · [contributing](docs/contributing.md)

## USAGE

1. Drift detection without adopting IaC. Works on infra that already exists, however it was created. No
  migration, no state file, no buy-in from the whole org.
2. Snapshots are git-native. Commit them, diff them in code review, gate deploys on them. Infra change review
  becomes the workflow engineers already have for code.
3. Incident triage in seconds. "What changed in prod between the last good deploy and now?" is one diff
  command instead of an hour in Activity Logs.
4. Audit and compliance evidence for free. A timestamped, deterministic record of environment state is exactly
  what SOC2/ISO reviewers ask for, generated as a byproduct of normal use.
5. Single static binary, Rust, read-only. No agent, no daemon, no write permissions, no data leaving the
  customer's network. That kills the security review that stalls most infra tooling sales and it drops into
  CI/cron trivially.

## Install

Prebuilt binaries are published for Linux, macOS, and Windows on every release.
No Rust toolchain required.

**Linux / macOS**

```bash
curl -fsSL https://raw.githubusercontent.com/uchiha-vivek/cloudctl/main/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/uchiha-vivek/cloudctl/main/install.ps1 | iex
```

Both scripts detect your platform, verify the download against the release
`SHA256SUMS`, and install `cloudctl` onto your `PATH`. Override the target with
`CLOUDCTL_VERSION` and `CLOUDCTL_INSTALL_DIR`.

**From crates.io**

```bash
cargo install cloudctl-cli
```

Or download an archive directly from the
[releases page](https://github.com/uchiha-vivek/cloudctl/releases):

| Platform | Asset |
|---|---|
| Linux x86_64 / ARM64 | `*-unknown-linux-musl.tar.gz` (static, runs on any distro) |
| macOS Intel / Apple Silicon | `*-apple-darwin.tar.gz` |
| Windows x64 / ARM64 | `*-pc-windows-msvc.zip` |

## Build from source

Requires Rust 1.78+ and, for real discovery, an authenticated Azure identity
(`az login`, or `AZURE_CLIENT_ID`/`AZURE_CLIENT_SECRET`/`AZURE_TENANT_ID` env vars).

```bash
cargo build --release
```

```bash
export CLOUDCTL_SUBSCRIPTION_ID=<your-subscription-id>
./target/release/cloudctl version
./target/release/cloudctl snapshot <resource-group>
./target/release/cloudctl diff snapshot.yaml
./target/release/cloudctl inventory
./target/release/cloudctl graph --export mermaid
```

Test:

```bash
cargo test --workspace
```

## Run it with Docker Compose

Copy `.env.example` to `.env` and fill in your Azure service-principal
credentials and subscription ID:

```bash
cp .env.example .env
```

Build the image:

```bash
docker compose build
```

Run any command (output written to `./snapshots` on the host):

```bash
docker compose run --rm cloudctl version
docker compose run --rm cloudctl snapshot <resource-group>
docker compose run --rm cloudctl diff snapshot.yaml
docker compose run --rm cloudctl inventory --json
docker compose run --rm cloudctl graph --export dot
```

## License

Licensed under the [Apache License, Version 2.0](LICENSE).

    SPDX-License-Identifier: Apache-2.0

Contributions are accepted under the same terms — see Section 5 of the
license. No separate CLA is required.
