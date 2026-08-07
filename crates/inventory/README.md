# cloudctl-inventory

Drives discovery through `cloudctl_core::Provider`, then filters
(`--kind`, `--name-contains`, `--tag`) and groups the results. Never talks
to a cloud SDK directly.
