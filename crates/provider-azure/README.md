# cloudctl-provider-azure

Azure Resource Manager discovery: authentication, REST calls, pagination,
retry/rate-limiting, and DTO → `cloudctl_models::Resource` mapping for
VMs, disks, NICs, public IPs, NSGs, VNets, subnets, and managed
identities. The only crate in the workspace that knows Azure exists.

See [`../../docs/providers.md`](../../docs/providers.md) for the resource
list and resilience behavior, and [`src/lib.rs`](src/lib.rs) for the
`wiremock`-based tests covering pagination/retry/auth-failure.
