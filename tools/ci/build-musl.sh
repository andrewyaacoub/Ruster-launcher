#!/bin/sh
# Called inside rust:alpine3.22 by game-build.yml, without release credentials.
set -eu

apk add --no-cache build-base pkgconf linux-headers alsa-lib-dev eudev-dev python3 git bash
git config --global --add safe.directory /work
# Match the shared release/SDK pin, not the image's bundled Rust or the moving stable channel.
bash tools/ci/rustup_install.sh --profile minimal --component llvm-tools
export RUSTUP_TOOLCHAIN="$(cat tools/ci/rust-version)"

# Static musl cannot dlopen the graphics/window libraries. Keep audio and controllers,
# and link against Alpine's native libraries rather than Ubuntu's glibc libraries.
export RUSTFLAGS='-C target-feature=-crt-static'
target=x86_64-unknown-linux-musl
bin="target/$target/release"
cargo build --release --locked --target "$target" \
  -p ruster-official --bin ruster-official -p ruster-client-lib --bin ruster-ctl \
  -p ruster-prepare --bin ruster-prepare -p ruster-server --bin ruster-server
# The official game (ruster-client's with Ruster's own parts, docs/layers.md) is what players
# get, under the game's name.
cp -f "$bin/ruster-official" "$bin/ruster-client"

set -- "$bin/ruster-client" "$bin/ruster-ctl" "$bin/ruster-prepare" "$bin/ruster-server"
python3 tools/check_imports.py --musl "$@"
python3 tools/check_cpu_baseline.py "$@"

# Even --help must never touch real player data.
export RUSTER_HOME="$(mktemp -d)"
export RUSTER_LAUNCHER_HOME="$(mktemp -d)"
export XDG_DATA_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$(mktemp -d)"
export RUSTER_LAUNCHER_NO_SELF_UPDATE=1 RUSTER_NO_AUDIO=1
"$bin/ruster-client" --help > "$RUSTER_HOME/client-help"
grep -q -- '--resources' "$RUSTER_HOME/client-help"
"$bin/ruster-ctl" --help > /dev/null
"$bin/ruster-prepare" --help > "$RUSTER_HOME/prepare-help"
grep -q -- '--minecraft-dir' "$RUSTER_HOME/prepare-help"
for binary in ruster-prepare ruster-server; do
  test "$("$bin/$binary" --version)" = "$binary $RUSTER_VERSION"
done

cargo run --locked --target "$target" -p xtask -- package \
  "$bin/ruster-client" dist/ruster-linux-musl-x86_64
tar -C dist -czf dist/ruster-linux-musl-x86_64.tar.gz ruster-linux-musl-x86_64
