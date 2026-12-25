# Built from the repository root: docker build -f crates/ruster-mod-registry/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the registry's Cargo.lock builds from a path (tests/test_service_images.py checks the list); cargo needs
# an optional dependency's manifest even with its feature off (ruster-shader-api).
COPY crates/ruster-core crates/ruster-core
COPY crates/ruster-mod-api-gen crates/ruster-mod-api-gen
COPY crates/ruster-game-discovery crates/ruster-game-discovery
COPY crates/ruster-mod-vocab crates/ruster-mod-vocab
# Vocab generation tracks native hook declarations without building gameplay.
COPY crates/ruster-client/src/game/native_hooks crates/ruster-client/src/game/native_hooks
COPY crates/ruster-mod-runtime crates/ruster-mod-runtime
COPY crates/ruster-mod-api-macros crates/ruster-mod-api-macros
COPY crates/ruster-mod-point-shape crates/ruster-mod-point-shape
COPY crates/ruster-mod-source crates/ruster-mod-source
COPY crates/ruster-mod-surface crates/ruster-mod-surface
COPY crates/ruster-mod-package crates/ruster-mod-package
COPY crates/ruster-release-sign crates/ruster-release-sign
COPY crates/ruster-shader-api crates/ruster-shader-api
COPY crates/ruster-mod-registry crates/ruster-mod-registry
RUN cargo build --release --locked --manifest-path crates/ruster-mod-registry/Cargo.toml

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/crates/ruster-mod-registry/target/release/ruster-mod-registry /usr/local/bin/
ENV REGISTRY_DB=/data/registry.sqlite3
# Railway mounts the ratings' volume at /data owned by root: hand it to nobody, then run as nobody (setpriv is
# util-linux's, in every Debian image).
CMD ["sh", "-c", "mkdir -p /data && chown nobody:nogroup /data && exec setpriv --reuid=nobody --regid=nogroup --clear-groups ruster-mod-registry"]
