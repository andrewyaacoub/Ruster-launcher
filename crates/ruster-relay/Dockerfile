# The Play with friends relay, for anyone to run (docs/play-with-friends.md, "Running your own relay").
# Build context: the repository root (the workspace's manifests and lockfile):
#   docker build -f crates/ruster-relay/Dockerfile -t ruster-relay .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p ruster-relay \
    && cp target/release/ruster-relay /ruster-relay

FROM debian:bookworm-slim
COPY --from=build /ruster-relay /usr/local/bin/ruster-relay
ENV PORT=7000
EXPOSE 7000
USER nobody
CMD ["ruster-relay"]
