# cloudctl-logging

`tracing-subscriber` setup shared by the CLI entry point. `RUST_LOG` wins
if set; otherwise level is derived from `--verbose`/`--debug`.
