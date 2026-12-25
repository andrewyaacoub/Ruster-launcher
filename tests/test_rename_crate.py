"""Crate renames must not rename player data paths or the separate registry repo."""
from contextlib import redirect_stdout
import importlib.util
import io
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("rename_crate", Path(__file__).resolve().parents[1] / "tools/rename_crate.py")
rename = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rename)


class RenameCrateTests(unittest.TestCase):
    def test_manifest_and_crate_paths_change_without_touching_player_paths(self):
        source = '''[package]
name = "ruster-mods"
[dependencies]
ruster-mods = { path = "../ruster-mods" }
[dev-dependencies.ruster-mods]
path = "../crates/ruster-mods"
# Put files in ruster-mods/ and enable them in ruster-mods.txt.
'''
        expected = '''[package]
name = "ruster-mod-package"
[dependencies]
ruster-mod-package = { path = "../ruster-mod-package" }
[dev-dependencies.ruster-mod-package]
path = "../crates/ruster-mod-package"
# Put files in ruster-mods/ and enable them in ruster-mods.txt.
'''
        self.assertEqual(rename.rewrite("crates/ruster-mods/Cargo.toml", source), expected)
        self.assertEqual(rename.destination("crates/ruster-mods/tests/file.hmod"),
                         "crates/ruster-mod-package/tests/file.hmod")
        self.assertEqual(rename.destination("crates/ruster-mods-other/src/lib.rs"),
                         "crates/ruster-mods-other/src/lib.rs")
        self.assertEqual(rename.rewrite("crates/ruster-mod-registry/tests/submit.rs", '../ruster-mods/tests/index'),
                         '../ruster-mod-package/tests/index')

    def test_rust_library_identifiers_and_link_arguments_change(self):
        source = '''use ruster_mods::{Content, Side};
mod ruster_mods { fn fixture() {} }
let link = "ruster_mods={}";
let module = ruster_mods::Package;
fn ruster_mods_test_name() {}
let folder = "ruster-mods";
let registry = "https://github.com/horizon-rust/horizon-mods";
'''
        expected = '''use ruster_mod_package::{Content, Side};
mod ruster_mod_package { fn fixture() {} }
let link = "ruster_mod_package={}";
let module = ruster_mod_package::Package;
fn ruster_mods_test_name() {}
let folder = "ruster-mods";
let registry = "https://github.com/horizon-rust/horizon-mods";
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/prebuilt.rs", source), expected)

    def test_generated_manifest_packages_do_not_rename_player_or_negative_strings(self):
        source = '''for name in [
    "ruster-mods",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "ruster-mods";
assert!(!dependencies.contains_key("ruster-mods"));
'''
        expected = '''for name in [
    "ruster-mod-package",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "ruster-mods";
assert!(!dependencies.contains_key("ruster-mods"));
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/api.rs", source), expected)
        self.assertEqual(rename.rewrite("launcher/src/export.rs", source), source)

    @unittest.skipUnless(shutil.which("rustfmt"), "requires rustfmt")
    def test_verify_rejects_an_unchanged_file_that_still_needs_the_mapping(self):
        with TemporaryDirectory() as directory, patch.object(rename, "ROOT", Path(directory)):
            crate = rename.ROOT / rename.OLD_PATH
            crate.mkdir(parents=True)
            (crate / "Cargo.toml").write_text('[package]\nname = "ruster-mods"\n')
            consumer = rename.ROOT / "consumer.rs"
            consumer.write_text("use ruster_mods::Manifest;\n")
            rename.run("git", "init", "-q")
            rename.run("git", "add", "--", rename.OLD_PATH, "consumer.rs")
            rename.run("git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                       "commit", "-qm", "Baseline")
            rename.run("git", "mv", rename.OLD_PATH, rename.NEW_PATH)
            (rename.ROOT / rename.NEW_PATH / "Cargo.toml").write_text(
                '[package]\nname = "ruster-mod-package"\n', newline="\n")
            with self.assertRaisesRegex(AssertionError, "unexpected content change: consumer.rs"):
                rename.verify("HEAD")
            consumer.write_text("use ruster_mod_package::Manifest;\n", newline="\n")
            with redirect_stdout(io.StringIO()):
                rename.verify("HEAD")

    def test_book_filters_and_translations_obey_the_boundary(self):
        source = '{{#include ../../crates/ruster-mods/src/lib.rs}}\n(crates/ruster-mods)\ncrates/ruster-mods/**\n'
        expected = '{{#include ../../crates/ruster-mod-package/src/lib.rs}}\n(crates/ruster-mod-package)\ncrates/ruster-mod-package/**\n'
        self.assertEqual(rename.rewrite("docs/modding/src/reference.md", source), expected)
        translation = '{"native.mods": "In ruster-mods; internal type ruster_mods::Package"}'
        self.assertEqual(rename.rewrite("crates/ruster-client/assets/ruster/lang/en_us.json", translation), translation)
        self.assertEqual(rename.rewrite("roadmap/roadmap.toml", 'dev = "ruster-mods/native/"'),
                         'dev = "ruster-mods/native/"')


if __name__ == "__main__":
    unittest.main()
