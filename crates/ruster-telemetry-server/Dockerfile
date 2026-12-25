# Built from the repository root: docker build -f crates/ruster-telemetry-server/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the server's Cargo.lock builds from a path (tests/test_service_images.py checks the list).
COPY crates/ruster-addresses crates/ruster-addresses
COPY crates/ruster-core crates/ruster-core
COPY crates/ruster-hooks crates/ruster-hooks
COPY crates/ruster-platform crates/ruster-platform
COPY crates/ruster-system crates/ruster-system
COPY crates/ruster-telemetry crates/ruster-telemetry
COPY crates/ruster-telemetry-server crates/ruster-telemetry-server
RUN cargo build --release --locked --manifest-path crates/ruster-telemetry-server/Cargo.toml

FROM debian:stable-slim
COPY --from=build /src/crates/ruster-telemetry-server/target/release/ruster-telemetry-server /usr/local/bin/
# Railway's proxy sets X-Real-IP to the client's address; it is the header the server read first before
# RUSTER_TELEMETRY_CLIENT_IP_HEADER existed, so this keeps the same address for the rate limits (README "Hosting").
ENV RUSTER_TELEMETRY_DB=/data/telemetry.sqlite3 RUSTER_TELEMETRY_TRUST_PROXY=1 \
    RUSTER_TELEMETRY_CLIENT_IP_HEADER=x-real-ip
CMD ["ruster-telemetry-server"]
