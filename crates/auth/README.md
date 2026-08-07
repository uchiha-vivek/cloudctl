# cloudctl-auth

Wraps Azure's default credential chain (`azure_identity`) behind
`cloudctl_core::CredentialProvider`, so `provider-azure` never depends on
`azure_identity` directly and can be tested against a fake credential.
