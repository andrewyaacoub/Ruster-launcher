#!/usr/bin/env python3
"""Mechanical extraction of launcher identity literals. Run once from repository root."""
from pathlib import Path

REPLACEMENTS = {
    'account.rs': {'"dev.playhorizon.launcher"': 'crate::identity::KEYCHAIN_SERVICE'},
    'data_location.rs': {'"ruster-launcher-location"': 'crate::identity::LOCATION_FOLDER'},
    'mac_update.rs': {'"ruster-launcher"': 'crate::identity::EXECUTABLE'},
    'installer.rs': {
        '"Ruster Launcher"': 'crate::identity::DISPLAY_NAME',
        '"ruster-launcher.exe"': 'crate::identity::WINDOWS_EXECUTABLE',
        '"Ruster"': 'crate::identity::PUBLISHER',
        '"https://playhorizon.dev"': 'crate::identity::ABOUT_URL',
        'r"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RusterLauncher"': 'crate::identity::UNINSTALL_KEY',
        'r"Software\\Ruster\\Launcher"': 'crate::identity::INSTALL_KEY',
        '"ruster-launcher-uninstall-"': 'crate::identity::UNINSTALL_PREFIX',
        '"ruster-launcher-setup"': 'crate::identity::SETUP_PREFIX',
        '"IMAGENAME eq ruster-launcher.exe"': 'crate::identity::PROCESS_FILTER',
        '"ruster-launcher.exe."': 'crate::identity::WINDOWS_EXECUTABLE_PREFIX',
        '"ruster-launcher"': 'crate::identity::EXECUTABLE',
        'r"Software\\Ruster"': 'crate::identity::REGISTRY_PARENT',
    },
}
for name, replacements in REPLACEMENTS.items():
    path = Path('launcher/src') / name
    text = path.read_text()
    # Test fixtures are independent inputs, not implementation literals.
    boundary = text.find('#[cfg(test)]')
    if boundary < 0:
        boundary = len(text)
    code, tests = text[:boundary], text[boundary:]
    for old, new in replacements.items():
        assert old in code, (name, old)
        code = code.replace(old, new)
    path.write_text(code + tests)
