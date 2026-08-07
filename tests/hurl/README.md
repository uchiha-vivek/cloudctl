# Hurl tests

These `.hurl` files exercise the ARM HTTP contract `cloudctl-provider-azure`
depends on, against `mock_server.py` — a small, dependency-free stand-in
for Azure Resource Manager. They never touch real Azure.

## Running locally

```bash
python3 tests/hurl/mock_server.py 4010 &
find tests/hurl -name '*.hurl' -print0 | xargs -0 -n1 hurl --test
kill %1
```

CI runs the same thing; see `.github/workflows/ci.yml`'s `hurl` job.

## Current coverage

| Command     | Happy path | Unauthorized | Not found | Invalid args | Server failure |
|-------------|:----------:|:------------:|:---------:|:-------------:|:---------------:|
| `inventory` | Yes | Yes | — | — | — |
| `snapshot`  | — | — | Yes | — | — |
| `diff`      | — | — | — | — | — |
| `graph`     | — | — | — | — | — |

This is a starter set demonstrating the pattern (see
[`../../docs/testing.md`](../../docs/testing.md)), not full coverage yet.
`crates/provider-azure/src/lib.rs`'s `wiremock` tests already cover
retry/pagination/auth-failure behavior at the Rust level — these Hurl
files are for validating the wire contract independently of the Rust
client. Expanding every command × failure mode is tracked in
[`../../docs/roadmap.md`](../../docs/roadmap.md).
