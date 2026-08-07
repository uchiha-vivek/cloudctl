//! Azure Resource Manager discovery provider.
//!
//! Implements [`cloudctl_core::Provider`] for Azure. All ARM-specific
//! concerns — authentication, REST payload shapes, pagination, retry,
//! rate limiting — are contained in this crate; nothing downstream
//! (`snapshot`, `inventory`, `diff`, `graph`, `cli`) knows Azure exists.

mod client;
mod dto;
mod mapping;
mod provider;
mod resources;

pub use client::ArmClient;
pub use provider::AzureProvider;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use cloudctl_core::{AccessToken, CredentialProvider, DiscoveryScope, Provider};
    use cloudctl_errors::CloudctlResult;
    use serde_json::json;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    struct FakeCredential;

    #[async_trait]
    impl CredentialProvider for FakeCredential {
        async fn get_token(&self, _scopes: &[&str]) -> CloudctlResult<AccessToken> {
            Ok(AccessToken {
                token: "fake-token".to_string(),
                expires_on: DateTime::<Utc>::from_timestamp(9_999_999_999, 0).unwrap(),
            })
        }
    }

    fn client_for(server: &MockServer) -> ArmClient {
        let credential: Arc<dyn CredentialProvider> = Arc::new(FakeCredential);
        ArmClient::with_base_url(credential, server.uri())
    }

    fn scope() -> DiscoveryScope {
        DiscoveryScope::resource_group("sub-1", "rg-prod")
    }

    #[tokio::test]
    async fn discovers_virtual_machine_with_extensions() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/virtualMachines$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "value": [{
                    "id": "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines/vm-1",
                    "name": "vm-1",
                    "location": "eastus",
                    "tags": {"env": "prod"},
                    "properties": {
                        "hardwareProfile": {"vmSize": "Standard_D4s_v5"},
                        "storageProfile": {"osDisk": {"osType": "Linux"}},
                        "networkProfile": {"networkInterfaces": []}
                    }
                }]
            })))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/extensions$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "value": [{
                    "name": "CustomScript",
                    "properties": {
                        "type": "CustomScriptExtension",
                        "publisher": "Microsoft.Compute",
                        "typeHandlerVersion": "1.10"
                    }
                }]
            })))
            .mount(&server)
            .await;

        // Empty responses for every other resource kind this provider discovers.
        for pattern in [
            r".*/disks$",
            r".*/networkInterfaces$",
            r".*/publicIPAddresses$",
            r".*/networkSecurityGroups$",
            r".*/virtualNetworks$",
            r".*/userAssignedIdentities$",
        ] {
            Mock::given(method("GET"))
                .and(path_regex(pattern))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": []})))
                .mount(&server)
                .await;
        }

        let provider = AzureProvider::with_client(client_for(&server));
        let resources = provider.discover(&scope()).await.unwrap();

        assert_eq!(resources.len(), 1);
        let cloudctl_models::Resource::VirtualMachine(vm) = &resources[0] else {
            panic!("expected a virtual machine");
        };
        assert_eq!(vm.vm_size, "Standard_D4s_v5");
        assert_eq!(vm.extensions.len(), 1);
        assert_eq!(vm.extensions[0].name, "CustomScript");
    }

    #[tokio::test]
    async fn retries_after_rate_limit_then_succeeds() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/disks$"))
            .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
            .up_to_n_times(1)
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/disks$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "value": [{
                    "id": "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/disks/disk-1",
                    "name": "disk-1",
                    "location": "eastus",
                    "tags": {},
                    "sku": {"name": "Premium_LRS"},
                    "managedBy": "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines/vm-1",
                    "properties": {"diskSizeGB": 128}
                }]
            })))
            .mount(&server)
            .await;

        let client = client_for(&server);
        let disks = crate::resources::discover_managed_disks(&client, &scope())
            .await
            .unwrap();

        assert_eq!(disks.len(), 1);
        let cloudctl_models::Resource::ManagedDisk(disk) = &disks[0] else {
            panic!("expected a managed disk");
        };
        assert_eq!(disk.disk_size_gb, 128);
        assert_eq!(disk.sku, "Premium_LRS");
    }

    #[tokio::test]
    async fn unauthorized_response_is_not_retried() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/networkSecurityGroups$"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let client = client_for(&server);
        let result = crate::resources::discover_network_security_groups(&client, &scope()).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn follows_pagination_next_link() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/publicIPAddresses$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "value": [{
                    "id": "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/publicIPAddresses/ip-1",
                    "name": "ip-1",
                    "location": "eastus",
                    "tags": {},
                    "properties": {"publicIPAllocationMethod": "Static", "ipAddress": "1.2.3.4"}
                }],
                "nextLink": format!("{}/page2", server.uri())
            })))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex(r".*/page2$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "value": [{
                    "id": "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/publicIPAddresses/ip-2",
                    "name": "ip-2",
                    "location": "eastus",
                    "tags": {},
                    "properties": {"publicIPAllocationMethod": "Dynamic"}
                }],
                "nextLink": null
            })))
            .mount(&server)
            .await;

        let client = client_for(&server);
        let ips = crate::resources::discover_public_ips(&client, &scope())
            .await
            .unwrap();

        assert_eq!(ips.len(), 2);
    }
}
