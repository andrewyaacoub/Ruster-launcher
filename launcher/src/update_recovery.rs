//! Advice for a launcher that cannot replace its own executable.
use std::path::Path;

/// Package-owned files must be replaced by their package manager, not a downloaded archive.
/// `/usr/local` is where an administrator copies programs by hand: no package manager owns it.
pub fn package_managed(target: &Path) -> bool {
    ["/usr", "/nix/store", "/app"]
        .iter()
        .any(|root| target.starts_with(root))
        && !target.starts_with("/usr/local")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_roots_are_matched_as_path_components() {
        for path in [
            "/usr/bin/ruster-launcher",
            "/nix/store/hash-ruster/bin/ruster-launcher",
            "/app/bin/ruster-launcher",
        ] {
            assert!(package_managed(Path::new(path)), "{path}");
        }
        for path in [
            "/home/player/Downloads/Ruster.AppImage",
            "/usr/local/bin/ruster-launcher",
            "/usr-backup/ruster-launcher",
            "/nix/storehouse/ruster-launcher",
            "/application/ruster-launcher",
            "/tmp/.mount_Ruster/usr/bin/ruster-launcher",
        ] {
            assert!(!package_managed(Path::new(path)), "{path}");
        }
    }
}
