---

## Install

**Linux / macOS**

```bash
curl -fsSL https://raw.githubusercontent.com/uchiha-vivek/cloudctl/main/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/uchiha-vivek/cloudctl/main/install.ps1 | iex
```

Or download an archive below and put `cloudctl` on your `PATH`. Linux builds are
statically linked against musl and run on any distribution — no glibc or OpenSSL
requirement.

| Platform | Asset |
|---|---|
| Linux x86_64 | `cloudctl-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64 | `cloudctl-vX.Y.Z-aarch64-unknown-linux-musl.tar.gz` |
| macOS Intel | `cloudctl-vX.Y.Z-x86_64-apple-darwin.tar.gz` |
| macOS Apple Silicon | `cloudctl-vX.Y.Z-aarch64-apple-darwin.tar.gz` |
| Windows x64 | `cloudctl-vX.Y.Z-x86_64-pc-windows-msvc.zip` |
| Windows ARM64 | `cloudctl-vX.Y.Z-aarch64-pc-windows-msvc.zip` |

Verify a download against `SHA256SUMS`:

```bash
sha256sum -c SHA256SUMS --ignore-missing
```
