# ruster-server in a container (docs/server.md, section 3). Build context: the repository root:
#   docker build -f packaging/server/Dockerfile -t ruster-server .
#
# The image holds none of Minecraft's files. Prepare them on the host from your own Minecraft 26.3
# (ruster-prepare --prepare, see packaging/PLAY.txt) and mount the folder it writes, read-only:
#   docker run -d --name ruster -p 25565:25565 --stop-timeout 180 \
#     -v ruster-data:/data \
#     -v /path/to/.local/ruster-client/26.3:/opt/ruster/.local/ruster-client/26.3:ro \
#     -e RUSTER_EULA=true -e RUSTER_WHITELIST=true -e RUSTER_PLAYERS=Alex,Steve -e RUSTER_OP=Alex \
#     ruster-server
#
# RUSTER_EULA=true accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for this server. The first
# start writes /data/server.toml from RUSTER_* (EULA, WORLD, SEED, PORT, WHITELIST, PLAYERS, OP); later
# starts use the file. Manage it with `docker exec ruster ruster-server status|cmd|backup|logs ...`.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# The server build of the game (no sound, no controllers: it needs neither ALSA nor udev) as ruster-engine.
RUN cargo build --release --locked -p ruster-game --no-default-features --bin ruster-client \
    && cargo build --release --locked -p ruster-server --bin ruster-server \
    && mkdir /out && cp target/release/ruster-client /out/ruster-engine && cp target/release/ruster-server /out/

FROM debian:bookworm-slim
RUN useradd --system --home-dir /data --shell /usr/sbin/nologin ruster \
    && mkdir -p /data /opt/ruster/.local/ruster-client \
    && chown ruster:ruster /data
COPY --from=build /out/ /opt/ruster/
ENV PATH=/opt/ruster:$PATH \
    RUSTER_NO_AUDIO=1
WORKDIR /data
VOLUME /data
EXPOSE 25565
USER ruster
# SIGTERM makes ruster-server stop the game cleanly (it saves first): give it --stop-timeout 180.
CMD ["sh", "-c", "test -f server.toml || ruster-server init --yes || exit 1; exec ruster-server run"]
