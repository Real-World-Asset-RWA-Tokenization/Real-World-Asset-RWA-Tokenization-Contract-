# syntax=docker/dockerfile:1

# ---- Stage 1: build the contract WASM artifacts ---------------------------
# wasm32v1-none is the Soroban production target: it disables wasm features
# (reference-types, multivalue) that the protocol's VM validator rejects.
FROM rust:1.97-bookworm AS builder
WORKDIR /build
COPY rust-toolchain.toml ./
RUN rustup target add wasm32v1-none
COPY Cargo.toml Cargo.lock ./
COPY contracts ./contracts
RUN cargo build --release --target wasm32v1-none --workspace

# ---- Stage 2: fetch the pinned stellar-cli binary --------------------------
FROM debian:bookworm-slim AS stellar-cli
ARG STELLAR_CLI_VERSION=27.1.0
# libdbus-1-3 is required by the stellar-cli binary (secure-store feature).
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates curl libdbus-1-3 \
  && rm -rf /var/lib/apt/lists/* \
  && curl -fsSL \
    "https://github.com/stellar/stellar-cli/releases/download/v${STELLAR_CLI_VERSION}/stellar-cli-${STELLAR_CLI_VERSION}-x86_64-unknown-linux-gnu.tar.gz" \
    -o /tmp/stellar.tar.gz \
  && tar -xzf /tmp/stellar.tar.gz -C /usr/local/bin \
  && chmod +x /usr/local/bin/stellar \
  && stellar --version

# ---- Stage 3: build the TypeScript CLI -----------------------------------
FROM node:22-bookworm-slim AS cli-builder
WORKDIR /cli
COPY cli/package.json cli/package-lock.json ./
RUN npm ci
COPY cli/ ./
RUN npm run build

# ---- Stage 4: runtime image ----------------------------------------------
FROM node:22-bookworm-slim AS runtime
ENV RWA_ROOT=/app
# libdbus-1-3 and libssl3 are required by the stellar-cli binary.
RUN apt-get update \
  && apt-get install -y --no-install-recommends jq libdbus-1-3 libssl3 \
  && rm -rf /var/lib/apt/lists/*

COPY --from=stellar-cli /usr/local/bin/stellar /usr/local/bin/stellar
COPY --from=builder /build/target/wasm32v1-none/release /app/target/wasm32v1-none/release

COPY --from=cli-builder /cli/dist /app/cli/dist
COPY --from=cli-builder /cli/bin /app/cli/bin
COPY --from=cli-builder /cli/package.json /app/cli/package.json
COPY --from=cli-builder /cli/package-lock.json /app/cli/package-lock.json
RUN cd /app/cli && npm ci --omit=dev --ignore-scripts

# Pure-JS key helpers used by the scripts and docker-deploy.sh
COPY scripts/derive-address.mjs scripts/generate-key.mjs /app/scripts/
COPY scripts/rwa-cli.sh /usr/local/bin/rwa
COPY .env.example /app/.env.example
RUN chmod +x /usr/local/bin/rwa

WORKDIR /app
ENTRYPOINT ["/usr/local/bin/rwa"]
