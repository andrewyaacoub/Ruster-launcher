# ruster-server: server.toml, the CLI and the supervisor. It finds the game beside itself, so the
# engine is linked into the same bin/ (crates/ruster-server/src/engine.rs `program_in`).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  ruster-engine,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "ruster-server";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=ruster-server"
    "--bin=ruster-server"
  ];

  nativeBuildInputs = [ pkg-config ];

  doCheck = false;

  postInstall = ''
    ln -s ${lib.getExe ruster-engine} $out/bin/ruster-engine
  '';

  passthru.engine = ruster-engine;

  meta = {
    description = "Host a Minecraft: Java Edition 26.3 server with Ruster, the game rewritten in Rust";
    longDescription = ''
      Holds none of Mojang's files: the server reads the game files you prepare from your own copy of
      Minecraft 26.3 with ruster-prepare (docs/hosting.md).
    '';
    homepage = "https://playhorizon.dev";
    license = lib.licenses.mit;
    mainProgram = "ruster-server";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
