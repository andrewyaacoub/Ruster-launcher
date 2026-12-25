# The server build of the game (`ruster-client --no-default-features`): the game without sound,
# controllers or Ruster's online extras, so it links neither ALSA nor udev. ruster-server runs it
# headless as `ruster-engine` (docs/hosting.md, packaging/server/Dockerfile).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "ruster-engine";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=ruster-client"
    "--bin=ruster-client"
  ];
  buildNoDefaultFeatures = true;

  nativeBuildInputs = [ pkg-config ];

  # The game's tests read the prepared vanilla files in .local/, which a build never has.
  doCheck = false;

  postInstall = ''
    mv $out/bin/ruster-client $out/bin/ruster-engine
  '';

  meta = {
    description = "Ruster's headless game engine, run by ruster-server";
    homepage = "https://playhorizon.dev";
    license = lib.licenses.mit;
    mainProgram = "ruster-engine";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
