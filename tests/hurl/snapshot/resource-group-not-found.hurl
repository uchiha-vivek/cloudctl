# Snapshotting a nonexistent resource group: ARM returns 404, cloudctl
# maps this to CloudctlError::NotFound (see crates/provider-azure/src/client.rs).
GET http://127.0.0.1:4010/notfound/subscriptions/sub-1/resourceGroups/rg-missing/providers/Microsoft.Compute/virtualMachines

HTTP 404
[Asserts]
jsonpath "$.error.code" == "ResourceGroupNotFound"
