# cloudctl-output

Human (table)/JSON/YAML rendering for resource lists, diff results, and
dependency graphs — one `Renderer<T>` implementation per domain type.
DOT/Mermaid graph export lives in `cloudctl-graph` instead, since those
aren't one of the `--output` formats.
