/// The release assets of each system Ruster ships for: (OS, architecture, the game, the launcher).
/// game-build.yml builds the game's, nightly-build.yml signs and publishes them, and launcher.yml
/// builds the launcher's (`platform_assets_are_published`).
pub const PLATFORMS: [(&str, &str, &str, &str); 5] = [
    (
        "linux",
        "x86_64",
        "ruster-linux-x86_64.tar.gz",
        if cfg!(ruster_fork_launcher) {
            "ruster-fork-launcher-linux-x86_64.tar.gz"
        } else {
            "ruster-launcher-linux-x86_64.tar.gz"
        },
    ),
    (
        "macos",
        "aarch64",
        "ruster-macos-arm64.zip",
        if cfg!(ruster_fork_launcher) {
            "ruster-fork-launcher-macos-arm64.zip"
        } else {
            "ruster-launcher-macos-arm64.zip"
        },
    ),
    // Intel Macs (#1161).
    (
        "macos",
        "x86_64",
        "ruster-macos-x64.zip",
        if cfg!(ruster_fork_launcher) {
            "ruster-fork-launcher-macos-x64.zip"
        } else {
            "ruster-launcher-macos-x64.zip"
        },
    ),
    (
        "windows",
        "x86_64",
        "ruster-windows-x64.zip",
        if cfg!(ruster_fork_launcher) {
            "ruster-fork-launcher-windows-x64.zip"
        } else {
            "ruster-launcher-windows-x64.zip"
        },
    ),
    (
        "windows",
        "aarch64",
        "ruster-windows-arm64.zip",
        if cfg!(ruster_fork_launcher) {
            "ruster-fork-launcher-windows-arm64.zip"
        } else {
            "ruster-launcher-windows-arm64.zip"
        },
    ),
];
