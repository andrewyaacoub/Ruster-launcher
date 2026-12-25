# Nix and NixOS

The repository is a flake (`flake.nix`, and the game's packages in `nix/`). It builds Ruster from source with nixpkgs'
`rustPlatform` and holds none of Mojang's files: the game files still come from `ruster-prepare` and your own
copy of Minecraft 26.3, as everywhere else ([hosting.md](hosting.md), step 2).

| Package | What | Systems |
|---|---|---|
| `ruster-server` | `ruster-server`, with `ruster-engine` (the game without sound or controllers) beside it | Linux, macOS (Apple Silicon) |
| `ruster-engine` | The server build of the game alone | Linux, macOS |
| `ruster-prepare` | `ruster-prepare`, with a JDK 25 for the exporters it compiles | Linux, macOS |
| `ruster-client` | The game and `ruster-ctl` | Linux, macOS |
| `ruster-launcher` | The launcher in an FHS environment (it builds native mods with Cargo) | Linux |

```sh
nix run github:horizon-rust/horizon#ruster-server -- --version
nix profile install github:horizon-rust/horizon#ruster-server
```

`overlays.default` adds them to `pkgs`; on Linux, `nix develop` gives the build environment of the workspace.

## Preparing the game files

`ruster-prepare` works in a writable folder (its pinned hashes, the exporters' sources, scratch files). The
Nix wrapper copies one to `$RUSTER_PREPARE_ROOT`, by default `~/.local/share/ruster-nix/prepare`, unless you
pass `--root`. Write the files where you want them with `--output`:

```sh
ruster-prepare --prepare --server-jar ~/Downloads/server.jar --output ~/ruster/26.3
```

## A server on NixOS: `services.ruster-server`

```nix
{
  inputs.ruster.url = "github:horizon-rust/horizon";

  outputs = { nixpkgs, ruster, ... }: {
    nixosConfigurations.box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ruster.nixosModules.ruster-server
        {
          services.ruster-server = {
            enable = true;
            eula = true;                      # you agree to https://aka.ms/MinecraftEULA
            openFirewall = true;              # port 25565 by default
            resources = "/srv/ruster/26.3";  # the folder ruster-prepare wrote, copied here
            init = { world = "survival"; players = [ "Alex" ]; op = "Alex"; };
            settings = { "world.difficulty" = "hard"; "server.max_players" = 10; };
          };
        }
      ];
    };
  };
}
```

- The server folder is `/var/lib/ruster-server` (`dataDir`), owned by the `ruster-server` user. The first
  start writes `server.toml` from `init`, as `ruster-server init` would. Every start then sets `port`,
  `resources` and `settings` with `ruster-server config set`, which checks them and keeps the rest of the
  file: the settings you don't name stay yours to edit.
- Give paths as strings, not Nix paths: a Nix path would copy the game files into the world-readable store.
- The service runs `ruster-server run` and stops it with SIGTERM, which saves the world first. Manage it as
  that user: `sudo -u ruster-server ruster-server --dir /var/lib/ruster-server status` (or `cmd`, `logs`,
  `backup`...).
- Nix decides the release: the update check is off (`RUSTER_NO_UPDATE_CHECK=1`) and `ruster-server update`
  refuses, since this isn't an install.sh install.
- The unit is hardened (read-only system, no home folders, no capabilities, its own `/tmp` and devices). A
  `resources` folder under `/home` isn't visible to it: keep it elsewhere, such as `/srv`.

### Preparing on the server

Instead of `resources`, `prepare` runs `ruster-prepare` before the server starts, from files you put on the
machine yourself: the 26.3 `server.jar` and a copy of the official launcher's game folder with 26.3 played
once (`versions/26.3`, `libraries`, `assets`), readable by the `ruster-server` user.

```nix
services.ruster-server.prepare = {
  enable = true;
  serverJar = "/srv/ruster/server.jar";
  minecraftDir = "/srv/ruster/minecraft";
};
```

It writes `/var/lib/ruster-server/game-files`, and runs again only when the `ruster-prepare` package or
those paths change. The `ruster-server-prepare` unit has no network at all: nothing is ever downloaded.
