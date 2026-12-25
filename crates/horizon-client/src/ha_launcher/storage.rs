//! Game storage locations: the folder that holds the player's worlds, packs, mods and options.
//!
//! The launcher keeps a list of folders in the app's private files (`storage-paths.txt`), and the
//! active one in `storage-path.txt` (empty or missing: the default Starling folder in shared
//! storage). StarlingActivity.sharedFolder reads the same file when the app starts, so a switch
//! takes effect on the next start: every folder keeps its own files.
//!
//! When a folder is chosen it is used as it is when it already holds ready files; otherwise the
//! player's files are imported from the current folder. Broken setting files in the chosen folder
//! are replaced with the good copies from the current folder.
use std::{fs, path::Path};

/// What the player made, imported with the game folder and repaired when broken.
const PLAYER_FILES: &[&str] = &[
    "saves",
    "backups",
    "resourcepacks",
    "datapacks",
    "shaderpacks",
    "horizon-mods",
    "screenshots",
    "skins",
    "servers.dat",
    "horizon-mods.txt",
    "horizon-graphics.txt",
    "horizon-extras.txt",
    "horizon-controller.txt",
    "horizon-player.txt",
    "horizon.txt",
    "touch-layout.json",
    "options.txt",
];

/// Settings files checked on a chosen folder: (name, is JSON).
const SETTING_FILES: [(&str, bool); 7] = [
    ("options.txt", false),
    ("horizon.txt", false),
    ("horizon-touch.json", true),
    ("horizon-graphics.txt", false),
    ("horizon-extras.txt", false),
    ("horizon-controller.txt", false),
    ("horizon-player.txt", false),
];

fn private_dir() -> std::path::PathBuf {
    horizon_client::logging::private_home()
}

fn list_file() -> std::path::PathBuf {
    private_dir().join("storage-paths.txt")
}

fn active_file() -> std::path::PathBuf {
    private_dir().join("storage-path.txt")
}

/// The active custom folder; empty means the default shared folder.
pub fn active() -> String {
    fs::read_to_string(active_file())
        .ok()
        .and_then(|text| text.lines().next().map(str::trim).map(str::to_owned))
        .filter(|path| valid_path(path))
        .unwrap_or_default()
}

/// The active location as shown in the launcher.
pub fn active_label() -> String {
    let path = active();
    if path.is_empty() {
        "Automatic (Starling folder)".into()
    } else {
        path
    }
}

/// An absolute folder path with no `..` and no line breaks.
pub fn valid_path(raw: &str) -> bool {
    let path = raw.trim();
    if path.len() <= 1 || path.len() > 400 {
        return false;
    }
    if !path.starts_with('/') || path.contains("..") || path.contains('\0') {
        return false;
    }
    if path.contains('\n') || path.contains('\r') {
        return false;
    }
    !path.split('/').any(|part| part == ".")
}

/// Saved locations: first the automatic default, then the custom folders in the order added.
pub fn saved() -> Vec<String> {
    let mut list = vec![String::new()];
    let text = fs::read_to_string(list_file()).unwrap_or_default();
    for line in text.lines() {
        let path = line.trim().trim_end_matches('/');
        if valid_path(path) && !list.iter().any(|p| p == path) {
            list.push(path.to_owned());
        }
    }
    let current = active();
    if !current.is_empty() && !list.iter().any(|p| p == &current) {
        list.push(current);
    }
    list
}

fn write_active(path: &str) -> Result<(), String> {
    let file = active_file();
    if path.trim().is_empty() {
        match fs::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Cannot save the storage location: {e}")),
        }
    } else {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("Cannot save the storage location: {e}"))?;
        }
        fs::write(&file, format!("{}\n", path.trim())).map_err(|e| {
            format!("Cannot save the storage location: {e}")
        })
    }
}

fn save_list(paths: &[String]) -> Result<(), String> {
    let file = list_file();
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Cannot save the storage locations: {e}"))?;
    }
    let mut text = String::new();
    for path in paths {
        if !path.is_empty() {
            text.push_str(path.trim());
            text.push('\n');
        }
    }
    fs::write(&file, text).map_err(|e| format!("Cannot save the storage locations: {e}"))
}

/// Use `raw` as the game storage folder, or the default folder when it is empty. Returns the
/// message shown in the launcher.
pub fn apply(current_home: &Path, raw: &str) -> Result<String, String> {
    let target = raw.trim().trim_end_matches('/');
    if target.is_empty() {
        write_active("")?;
        return Ok("Game storage set to the default Starling folder. Restart the app to use it.".into());
    }
    if !valid_path(target) {
        return Err(
            "Use an absolute folder path without '..', for example /storage/emulated/0/Games/Ruster."
                .into(),
        );
    }
    let dest = Path::new(target);
    if dest.exists() && !dest.is_dir() {
        return Err(format!("{target} is a file, not a folder."));
    }
    if dest == private_dir().as_path() {
        return Err(
            "Choose a folder inside or beside the app folder, not the app's own files folder."
                .into(),
        );
    }
    fs::create_dir_all(dest).map_err(|e| format!("Cannot create {target}: {e}"))?;
    let imported = import_files(current_home, dest);
    let repaired = repair_settings(current_home, dest);
    for folder in ["saves", "resourcepacks", "shaderpacks", "horizon-mods"] {
        let _ = fs::create_dir_all(dest.join(folder));
    }
    let mut list = saved();
    if !list.iter().any(|p| p == target) {
        list.push(target.to_owned());
    }
    save_list(&list)?;
    write_active(target)?;
    let mut note = format!("Game storage set to {target}.");
    if imported > 0 {
        note.push_str(&format!(" Imported {imported} item(s) from the current folder."));
    }
    if repaired {
        note.push_str(" Repaired broken settings files.");
    }
    note.push_str(" Restart the app to use it.");
    Ok(note)
}

/// A folder with ready files (options.txt) is used as it is: only missing pieces are filled in.
fn import_files(current_home: &Path, dest: &Path) -> usize {
    if dest.join("options.txt").is_file() {
        return 0;
    }
    let mut copied = 0;
    for name in PLAYER_FILES {
        let source = current_home.join(name);
        if !source.exists() {
            continue;
        }
        if copy_missing(&source, &dest.join(name)) {
            copied += 1;
        }
    }
    copied
}

fn copy_missing(source: &Path, dest: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(source) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return false;
    }
    if meta.is_file() {
        if dest.exists() {
            return false;
        }
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        return fs::copy(source, dest).is_ok();
    }
    if meta.is_dir() {
        if dest.is_file() {
            return false;
        }
        let mut any = false;
        if let Ok(entries) = fs::read_dir(source) {
            for entry in entries.flatten() {
                if copy_missing(&entry.path(), &dest.join(entry.file_name())) {
                    any = true;
                }
            }
        }
        return any;
    }
    false
}

fn is_broken(path: &Path, json: bool) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    if bytes.is_empty() || bytes.contains(&0) {
        return true;
    }
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return true;
    };
    if json {
        return serde_json::from_str::<serde_json::Value>(text).is_err();
    }
    !text.lines().any(|line| line.contains('=') || line.contains(':'))
}

/// Replace broken settings files in `dest` with the good copies in `current_home`.
fn repair_settings(current_home: &Path, dest: &Path) -> bool {
    let mut fixed = false;
    if current_home == dest {
        return false;
    }
    for (name, json) in SETTING_FILES {
        let target = dest.join(name);
        if target.is_file() && !is_broken(&target, json) {
            continue;
        }
        let source = current_home.join(name);
        if source.is_file() && !is_broken(&source, json) {
            if let Ok(bytes) = fs::read(&source)
                && fs::write(&target, bytes).is_ok()
            {
                fixed = true;
            }
        } else if target.is_file() && fs::remove_file(&target).is_ok() {
            fixed = true;
        }
    }
    fixed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "horizon-storage-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn valid_paths_are_absolute_and_plain() {
        assert!(valid_path("/storage/emulated/0/Games/Ruster"));
        assert!(!valid_path(""));
        assert!(!valid_path("relative/path"));
        assert!(!valid_path("/storage/../etc"));
        assert!(!valid_path("/storage/./Starling"));
    }

    #[test]
    fn choosing_a_folder_imports_and_repairs_files() {
        let root = scratch("apply");
        let current = root.join("current");
        let target = root.join("target");
        fs::create_dir_all(current.join("saves/World")).unwrap();
        fs::write(current.join("options.txt"), "version:3955\nfov:0.0\n").unwrap();
        fs::write(current.join("saves/World/level.dat"), b"world").unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("options.txt"), b"\0broken").unwrap();

        assert!(repair_settings(&current, &target));
        assert_eq!(
            fs::read_to_string(target.join("options.txt")).unwrap(),
            "version:3955\nfov:0.0\n"
        );
        // A folder with repaired options now looks ready, so import leaves it alone.
        assert_eq!(import_files(&current, &target), 0);
        fs::remove_file(target.join("options.txt")).unwrap();
        assert!(import_files(&current, &target) > 0);
        assert!(target.join("options.txt").is_file());
        assert!(target.join("saves/World/level.dat").is_file());
        fs::remove_dir_all(&root).unwrap();
    }
}
