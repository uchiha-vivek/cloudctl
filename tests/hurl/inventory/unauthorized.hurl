# Inventory against an invalid/expired token: ARM returns 401, cloudctl
# maps this to CloudctlError::Unauthorized without retrying (see
# crates/provider-azure/src/client.rs and its `unauthorized_response_is_not_retried` test).
GET http://127.0.0.1:4010/unauthorized/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines

HTTP 401
[Asserts]
jsonpath "$.error.code" == "AuthenticationFailed"
