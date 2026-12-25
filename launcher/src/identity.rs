//! Repository-selected identity. An upstream build retains its original namespaces.
macro_rules! identity {
    ($($name:ident: $upstream:literal => $fork:literal),* $(,)?) => {$ (
        pub const $name: &str = if cfg!(ruster_fork_launcher) { $fork } else { $upstream };
    )*};
}
identity! {
    VERSION_PREFIX: "ruster-launcher " => "ruster-fork-launcher ",
    DESKTOP_ENTRY: "ruster-launcher.desktop" => "io.github.arismoko.rusterfork.launcher.desktop",
    WINDOW_TITLE: "Ruster" => "Ruster Fork Launcher (arismoko)",
    QUIT_LABEL: "Quit Ruster Launcher" => "Quit Ruster Fork Launcher (arismoko)",
    DISPLAY_NAME: "Ruster Launcher" => "Ruster Fork Launcher (arismoko)",
    EXECUTABLE: "ruster-launcher" => "ruster-fork-launcher",
    WINDOWS_EXECUTABLE: "ruster-launcher.exe" => "ruster-fork-launcher.exe",
    WINDOWS_EXECUTABLE_PREFIX: "ruster-launcher.exe." => "ruster-fork-launcher.exe.",
    APP_ID: "ruster-launcher" => "io.github.arismoko.rusterfork.launcher",
    KEYCHAIN_SERVICE: "dev.playhorizon.launcher" => "io.github.arismoko.rusterfork.launcher",
    LOCATION_FOLDER: "ruster-launcher-location" => "ruster-fork-arismoko-location",
    LAUNCHER_FOLDER: "ruster-launcher" => "ruster-fork-arismoko/launcher",
    GAME_FOLDER: "ruster" => "ruster-fork-arismoko/game",
    PUBLISHER: "Ruster" => "arismoko",
    UNINSTALL_KEY: "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RusterLauncher" => "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ArismokoRusterForkLauncher",
    INSTALL_KEY: "Software\\Ruster\\Launcher" => "Software\\ArismokoRusterFork\\Launcher",
    REGISTRY_PARENT: "Software\\Ruster" => "Software\\ArismokoRusterFork",
    UNINSTALL_PREFIX: "ruster-launcher-uninstall-" => "ruster-fork-launcher-uninstall-",
    SETUP_PREFIX: "ruster-launcher-setup" => "ruster-fork-launcher-setup",
    PROCESS_FILTER: "IMAGENAME eq ruster-launcher.exe" => "IMAGENAME eq ruster-fork-launcher.exe",
}

/// Product home used by the Windows installer's About link.
pub const ABOUT_URL: &str = if cfg!(ruster_fork_launcher) {
    ruster_addresses::FORK_LAUNCHER_ABOUT
} else {
    ruster_addresses::LAUNCHER_ABOUT
};

/// The complete launcher-owned suffix, not just a generic leaf selected by an override.
/// Uninstallation keeps the existing named-folder guard for relocated data as well.
pub fn owns_launcher_data_dir(path: &std::path::Path) -> bool {
    let mut actual = path.components().rev();
    std::path::Path::new(LAUNCHER_FOLDER)
        .components()
        .rev()
        .all(|expected| {
            actual.next().is_some_and(|component| {
                component
                    .as_os_str()
                    .eq_ignore_ascii_case(expected.as_os_str())
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn data_removal_requires_the_complete_owned_namespace() {
        let profile = Path::new("profile");
        assert!(owns_launcher_data_dir(&profile.join(LAUNCHER_FOLDER)));
        assert!(owns_launcher_data_dir(
            &profile.join(LAUNCHER_FOLDER.to_ascii_uppercase())
        ));
        let other = if cfg!(ruster_fork_launcher) {
            "ruster-launcher"
        } else {
            "ruster-fork-arismoko/launcher"
        };
        for unowned in [
            other,
            "launcher",
            "unrelated/launcher",
            "not-ruster-fork-arismoko/launcher",
        ] {
            assert!(!owns_launcher_data_dir(&profile.join(unowned)), "{unowned}");
        }
    }
}
