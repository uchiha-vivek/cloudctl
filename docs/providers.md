# Provider model

`cloudctl` never hardcodes a cloud provider outside of two places: the
`provider-<name>` crate itself, and the one match arm in
`crates/providers/src/lib.rs` that constructs it.

## The `Provider` trait

```rust
#[async_trait]
pub trait Provider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn discover(&self, scope: &DiscoveryScope) -> CloudctlResult<Vec<Resource>>;
}
```

`discover` is the entire contract: given a subscription (and optionally a
narrower resource-group scope), return every resource the provider knows
how to find, normalized into [`cloudctl_models::Resource`](../crates/models/src/resource.rs).
Pagination, retries, rate limiting, and authentication are entirely the
provider's responsibility — the rest of the workspace never sees them.

## Adding a new provider

1. Create `crates/provider-<name>` depending on `cloudctl-core`,
   `cloudctl-models`, `cloudctl-errors`, and whatever SDK/HTTP client the
   provider needs.
2. Implement `Provider` for a `<Name>Provider` struct.
3. Register it in `crates/providers/src/lib.rs`:
   ```rust
   match name {
       "azure" => Ok(Arc::new(AzureProvider::from_default_chain()?)),
       "aws" => Ok(Arc::new(AwsProvider::from_default_chain()?)),
       other => Err(/* ... */),
   }
   ```
4. Add the name to `SUPPORTED_PROVIDERS`.

No changes to `cli`, `snapshot`, `inventory`, `diff`, `graph`, or `output`
are required.

## Azure (Phase 1)

`provider-azure` talks to Azure Resource Manager (ARM) directly over REST
via `reqwest`, authenticating through `azure_identity`'s default credential
chain (`cloudctl-auth`). Direct REST was chosen over the generated
`azure_mgmt_*` SDK crates so that:

- requests can be pointed at a `wiremock` server in tests (`ArmClient::with_base_url`),
- retry/pagination/rate-limit behavior is implemented once, generically, in
  `provider-azure/src/client.rs`, instead of depending on however many
  generated SDK crates handle it (or don't).

### Supported resources

| Resource | ARM type |
|---|---|
| Virtual Machines (+ extensions) | `Microsoft.Compute/virtualMachines` |
| Managed Disks | `Microsoft.Compute/disks` |
| Network Interfaces | `Microsoft.Network/networkInterfaces` |
| Public IPs | `Microsoft.Network/publicIPAddresses` |
| Network Security Groups | `Microsoft.Network/networkSecurityGroups` |
| Virtual Networks + Subnets | `Microsoft.Network/virtualNetworks` |
| Managed Identities (user-assigned) | `Microsoft.ManagedIdentity/userAssignedIdentities` |

### Resilience

- **Pagination**: every list call follows ARM's `nextLink` until exhausted.
- **Retry**: `429` responses back off using the `Retry-After` header;
  `5xx` responses back off exponentially. Both retry up to 5 times.
- **Auth failures** (`401`/`403`) and **not found** (`404`) are returned
  immediately, without retrying.

See [`crates/provider-azure/src/lib.rs`](../crates/provider-azure/src/lib.rs)
for `wiremock`-based tests covering all three behaviors.

## Roadmap

AWS, GCP, Kubernetes, DigitalOcean, and Hetzner providers are not yet
implemented. See [roadmap.md](roadmap.md).
