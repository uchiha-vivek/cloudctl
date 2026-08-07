# Inventory happy path: listing VMs returns 200 with the expected shape.
GET http://127.0.0.1:4010/happy/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines

HTTP 200
[Asserts]
jsonpath "$.value[0].name" == "web-1"
jsonpath "$.value[0].properties.hardwareProfile.vmSize" == "Standard_D4s_v5"
