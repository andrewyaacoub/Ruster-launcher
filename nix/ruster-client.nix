# The game (ruster-client, with sound, controllers and Ruster's extras) and ruster-ctl, the tool
# that drives it (docs/agent-control.md). Start it with `ruster-client --resources DIR`, DIR being
# what ruster-prepare wrote.
{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  callPackage,
  alsa-lib,
  udev,
  vulkan-loader,
  wayland,
  libxkbcommon,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  version,
}:
let
  # wgpu and winit open these with dlopen, so the linker never records them.
  dlopened = [
    vulkan-loader
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];
in
rustPlatform.buildRustPackage {
  pname = "ruster-client";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=ruster-client"
    "--bin=ruster-client"
    "--package=ruster-client-lib"
    "--bin=ruster-ctl"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    alsa-lib
    udev
  ];

  doCheck = false;

  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopened} $out/bin/ruster-client
  '';

  meta = {
    description = "Ruster, Minecraft: Java Edition 26.3 rewritten in Rust, and ruster-ctl";
    homepage = "https://playhorizon.dev";
    license = lib.licenses.mit;
    mainProgram = "ruster-client";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
