"""Keep conflict reporting aligned with the area export ownership contract."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('sync_policies', Path(__file__).resolve().parents[1] / 'tools/sync/resolve_policies.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class SyncAreaTests(unittest.TestCase):
    def test_areas(self):
        cases = {
            'launcher/lang/fr.json': 'translations',
            'crates/ruster-client/assets/ruster/lang/fr_fr.json': 'translations',
            'crates/ruster-client/src/game/entities/entity.rs': 'game',
            'crates/ruster-client/src/game.rs': 'clientroot',
            'crates/ruster-client-render/src/gfx.rs': 'renderlauncher',
            'launcher/src/main.rs': 'renderlauncher',
            'crates/ruster-world/src/lib.rs': 'crates',
            'docs/api.md': 'toolsdocs',
        }
        for path, expected in cases.items():
            with self.subTest(path=path):
                self.assertEqual(module.area(path), expected)
