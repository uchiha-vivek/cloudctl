# syntax=docker/dockerfile:1
FROM rust:1.89-slim-bookworm AS builder
WORKDIR /build
# No libssl-dev: the dependency tree is OpenSSL-free (rustls + ring), which is
# also what lets the release workflow build static musl binaries.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release -p cloudctl-cli

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/cloudctl /usr/local/bin/cloudctl
ENTRYPOINT ["cloudctl"]
CMD ["--help"]
