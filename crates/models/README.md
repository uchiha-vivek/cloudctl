# cloudctl-models

Pure, `serde`-serializable data structures shared by every crate:
`Resource` and its variants, `Snapshot`, `DiffResult`, `GraphExport`.

No cloud SDK dependency, ever — provider crates translate their SDK
responses into these types. See [`../../docs/snapshot-format.md`](../../docs/snapshot-format.md).
