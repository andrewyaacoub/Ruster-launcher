#!/usr/bin/env python3
"""Stage repository-specific launcher packaging without modifying upstream templates.

The returned directory contains the existing packaging scripts and their private inputs.
Run linux/appimage.sh or macos/package.sh from that directory as usual.
"""
import argparse
import shutil
from pathlib import Path

UPSTREAM = 'horizon-rust/horizon'
FORK = 'arismoko/horizon'

def stage(source: Path, destination: Path, repository: str):
    if repository not in (UPSTREAM, FORK):
        raise ValueError(f'Unsupported launcher repository: {repository}')
    shutil.copytree(source, destination)
    if repository == UPSTREAM:
        return
    replacements = {
        'ruster-launcher': 'ruster-fork-launcher',
        'ruster-fork-launcher.desktop': 'io.github.arismoko.rusterfork.launcher.desktop',
        'dev.ruster.launcher': 'io.github.arismoko.rusterfork.launcher',
        'Ruster.app': 'Ruster Fork Launcher (arismoko).app',
        '<string>Ruster</string>': '<string>Ruster Fork Launcher (arismoko)</string>',
        'Name=Ruster\n': 'Name=Ruster Fork Launcher (arismoko)\n',
        'StartupWMClass=ruster-fork-launcher': 'StartupWMClass=io.github.arismoko.rusterfork.launcher',
    }
    for name in ('linux/appimage.sh', 'linux/ruster-launcher.desktop', 'macos/package.sh', 'macos/Info.plist'):
        path = destination / name
        text = path.read_text()
        for old, new in replacements.items():
            text = text.replace(old, new)
        if name == 'macos/package.sh':
            # Spaces in the fork's bundle name must remain one shell argument.
            text = text.replace('app=$out/Ruster Fork Launcher (arismoko).app', 'app="$out/Ruster Fork Launcher (arismoko).app"')
            text = text.replace('--keepParent Ruster Fork Launcher (arismoko).app', '--keepParent "Ruster Fork Launcher (arismoko).app"')
            text = text.replace('identity=${MACOS_SIGN_IDENTITY:--}', 'identity=-')
            text = text.replace('"title": "Ruster"', '"title": "Ruster Fork Launcher (arismoko)"')
            text = text.replace('"$out/dmg.json" Ruster "$dmg"', '"$out/dmg.json" "Ruster Fork Launcher (arismoko)" "$dmg"')
        path.write_text(text)
    (destination / 'linux/ruster-launcher.desktop').rename(destination / 'linux/io.github.arismoko.rusterfork.launcher.desktop')
    shutil.copyfile(source / 'icons/fork/launcher.ico', destination / 'icons/ruster.ico')
    shutil.copyfile(source / 'icons/fork/launcher.icns', destination / 'icons/ruster.icns')
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        shutil.copyfile(source / f'icons/fork/{size}.png', destination / f'icons/hicolor/{size}x{size}/apps/ruster.png')
    shutil.copyfile(source / 'icons/fork/launcher.svg', destination / 'icons/hicolor/scalable/apps/ruster.svg')

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--repository', default=FORK, choices=(UPSTREAM, FORK))
    args = parser.parse_args()
    stage(Path(__file__).resolve().parents[1] / 'packaging', args.destination, args.repository)
