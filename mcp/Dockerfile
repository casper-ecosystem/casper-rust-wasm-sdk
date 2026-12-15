# Hub / Cursor runtime: interchouette/casper-rust-wasm-sdk-mcp:{dev,latest,$APP_VERSION}
# Slim MCP that drives the SDK (stdio or HTTP :5790).
# Webclient embeds the same binary (docker/Dockerfile.cicd); that image is the SPA + /mcp demo.
#   docker build -f mcp/Dockerfile -t casper-rust-wasm-sdk-mcp:local .

ARG RUST_IMAGE=rust:slim-bookworm
ARG RUNTIME_IMAGE=debian:bookworm-slim

FROM ${RUST_IMAGE} AS builder

RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    ca-certificates \
    pkg-config \
    libssl-dev \
    git \
    binutils \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /work
COPY Cargo.toml Cargo.lock ./
COPY .cargo/config.toml ./.cargo/config.toml
COPY src ./src
COPY mcp ./mcp
COPY examples/desktop/casperatatui ./examples/desktop/casperatatui
COPY examples/desktop/tauri/src-tauri ./examples/desktop/tauri/src-tauri
COPY tests/integration/rust ./tests/integration/rust

RUN cargo build -p casper-rust-wasm-sdk-mcp --release \
  && strip -s target/release/casper-rust-wasm-sdk-mcp \
  && cp target/release/casper-rust-wasm-sdk-mcp /casper-rust-wasm-sdk-mcp

FROM ${RUNTIME_IMAGE} AS runtime

RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates \
  && rm -rf /var/lib/apt/lists/*

COPY --from=builder /casper-rust-wasm-sdk-mcp /usr/local/bin/casper-rust-wasm-sdk-mcp

ENV CASPER_SDK_MCP_ADDR=0.0.0.0:5790 \
    CASPER_RPC_URL=http://host.docker.internal:11101 \
    CASPER_NODE_URL=host.docker.internal:28101 \
    RUST_LOG=warn \
    SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt

EXPOSE 5790

# Default stdio for Cursor; pass --http --listen for Docker HTTP (see docker-compose.mcp.yml).
ENTRYPOINT ["casper-rust-wasm-sdk-mcp"]
