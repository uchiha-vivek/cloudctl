# Commands

## Global flags

| Flag              | Description                                                        |
|--------------------|--------------------------------------------------------------------|
| `--subscription`   | Azure subscription ID. Falls back to `CLOUDCTL_SUBSCRIPTION_ID`/`AZURE_SUBSCRIPTION_ID`. |
| `--output <fmt>`   | `human` (default), `json`, or `yaml`.                              |
| `--json`           | Shorthand for `--output json`.                                     |
| `--yaml`           | Shorthand for `--output yaml`.                                     |
| `-v, --verbose`    | Info-level logging.                                                |
| `--debug`          | Debug-level logging (also shows log targets).                      |

Authentication always goes through Azure's default credential chain
(environment variables → workload identity → managed identity → Azure
CLI login) — there is no `cloudctl login`; run `az login` first if you're
authenticating interactively.

## `cloudctl snapshot <resource-group>`

Discovers every supported resource in `<resource-group>` and writes a
deterministic `snapshot.yaml`.

```bash
cloudctl snapshot rg-prod
cloudctl snapshot rg-prod --out snapshots/rg-prod-2024-01-01.yaml
```

| Flag    | Description                              |
|---------|-------------------------------------------|
| `--out` | Output path (default: `./snapshot.yaml`). |

## `cloudctl diff <snapshot-file>`

Compares the **current** Azure environment against a previously saved
snapshot and reports added/removed/modified resources.

```bash
cloudctl diff snapshot.yaml
cloudctl diff snapshot.yaml --resource-group rg-staging --json
```

| Flag                | Description                                                          |
|----------------------|-----------------------------------------------------------------------|
| `--resource-group`  | Override the resource group recorded in the snapshot's metadata.     |

## `cloudctl inventory`

Lists every discovered resource, optionally filtered.

```bash
cloudctl inventory
cloudctl inventory --resource-group rg-prod
cloudctl inventory --kind virtual_machine
cloudctl inventory --name-contains web --tag env=prod
cloudctl inventory --json
cloudctl inventory --yaml
```

| Flag               | Description                                      |
|---------------------|---------------------------------------------------|
| `--resource-group` | Restrict to one resource group (default: whole subscription). |
| `--kind`           | Restrict to one resource kind, e.g. `virtual_machine`. |
| `--name-contains`  | Case-insensitive substring match on resource name. |
| `--tag key=value`  | Restrict to resources with an exact tag match.     |

## `cloudctl graph`

Builds the resource dependency graph (`VM -> NIC -> Subnet -> VNet`,
`Subnet -> NSG`, `VM -> ManagedDisk`, `VM -> ManagedIdentity`).

```bash
cloudctl graph
cloudctl graph --resource-group rg-prod
cloudctl graph --export dot > graph.dot
cloudctl graph --export mermaid > graph.mmd
```

| Flag               | Description                                        |
|---------------------|------------------------------------------------------|
| `--resource-group` | Restrict to one resource group.                      |
| `--export`         | `dot` or `mermaid` text instead of `--output` rendering. |

## `cloudctl version`

```bash
cloudctl version
```
