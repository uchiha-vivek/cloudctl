# cloudctl-providers

The provider registry: `create_provider("azure")` constructs a
`Arc<dyn Provider>` by name. Adding a new cloud means adding one match
arm here — see [`../../docs/providers.md`](../../docs/providers.md).
