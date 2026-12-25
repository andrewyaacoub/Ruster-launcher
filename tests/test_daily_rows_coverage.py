"""Every test moved to the daily run is run by some leg of the daily matrix (tools/ci/check_ignored_test_rows.py)."""
import importlib.util
import json
import subprocess
import sys
import unittest
import unittest.mock
from pathlib import Path

from tools.ci import ignored_shards, ignored_tests

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("check_ignored_test_rows", ROOT / "tools/ci/check_ignored_test_rows.py")
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)

FULL = [*ignored_shards.expand(ignored_shards.SHARDS), *ignored_shards.DAILY_ROWS_LEGS.values()]


def row(package, test, target="lib"):
    return ignored_tests.Row(package, test, target, "daily", f"daily-{package}.txt", "slow")


class DailyRowsCoverage(unittest.TestCase):
    TARGETS = {"ruster-world": {"lib", "test:integration"}, "ruster-relay": {"lib", "test:tunnel"},
               "ruster-client": {"lib", "bin:ruster-client", "test:lan_bot"}}

    def test_the_committed_rows_all_run_in_the_full_daily_matrix(self):
        rows = ignored_tests.daily_rows()
        self.assertTrue(rows)
        self.assertEqual(check.daily_problems(rows, ignored_shards.workspace_targets(), FULL), [])

    def test_the_full_matrix_has_the_daily_rows_leg(self):
        printed = subprocess.run([sys.executable, str(ROOT / "tools/ci/ignored_shards.py"), "--matrix", "--all"],
                                 capture_output=True, text=True, check=True).stdout
        legs = json.loads(printed.removeprefix("matrix="))["shard"]
        self.assertIn(ignored_shards.DAILY_ROWS, legs)
        self.assertIn("daily-rows-launcher", legs)

    def test_a_row_no_leg_runs_fails(self):
        rows = [row("ruster-world", "a"), row("ruster-relay", "b", "test:tunnel")]
        self.assertEqual(check.daily_problems(rows, self.TARGETS, FULL), [])
        # Without the daily-rows leg the relay's integration test would run nowhere; the world's library is its shard's.
        problems = check.daily_problems(rows, self.TARGETS, ignored_shards.expand(ignored_shards.SHARDS))
        self.assertEqual(len(problems), 1)
        self.assertIn("ruster-relay b: no leg runs it", problems[0])
        problems = check.daily_problems(rows, self.TARGETS, [ignored_shards.DAILY_ROWS])
        self.assertEqual(len(problems), 1)
        self.assertIn("no leg runs ruster-world's shard", problems[0])

    def test_a_row_must_name_a_package_and_one_of_its_targets(self):
        problems = check.daily_problems([row("ruster-nothing", "a"), row("ruster-relay", "b", "test:missing")],
                                        self.TARGETS, FULL)
        self.assertIn("ruster-nothing is not a workspace package", problems[0])
        self.assertIn("ruster-relay has no target test:missing", problems[1])

    def test_each_row_runs_in_exactly_one_place(self):
        rows = [row("ruster-world", "a"), row("ruster-world", "b", "test:integration"),
                row("ruster-client", "c", "test:lan_bot"), row("ruster-relay", "d")]
        groups = ignored_tests.daily_rows_groups(rows)
        for entry in rows:
            in_shard = ignored_tests.shard_runs(entry.package, entry.reference)
            in_leg = entry.test in groups.get((entry.package, entry.reference), ())
            self.assertNotEqual(in_shard, in_leg, entry)

    def test_the_command_passes_on_the_committed_rows(self):
        result = subprocess.run([sys.executable, str(ROOT / "tools/ci/check_ignored_test_rows.py")],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("; 0 problems", result.stdout)


class DailyRowsMatchTheSource(unittest.TestCase):
    """The rows and the `#[ignore = "daily"]` attributes agree both ways, by package and function name."""
    CLIENT = {"ruster-client", "ruster-client-lib"}

    def test_the_committed_rows_and_attributes_agree(self):
        functions = check.daily_functions()
        self.assertTrue(functions)
        self.assertEqual(check.source_problems(ignored_tests.daily_rows(), functions), [])

    def test_an_attribute_without_a_row_fails_with_what_to_do(self):
        problems = check.source_problems([], [("crates/ruster-relay/tests/tunnel.rs", 9, "slow", {"ruster-relay"})])
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("crates/ruster-relay/tests/tunnel.rs:9: `slow` is #[ignore"))
        self.assertIn("tools/ci/move_to_daily.py apply", problems[0])

    def test_a_row_without_an_attribute_fails_with_what_to_do(self):
        problems = check.source_problems([row("ruster-relay", "gone", "test:tunnel")], [])
        self.assertEqual(len(problems), 1)
        self.assertIn("ruster-relay gone: no function `gone`", problems[0])
        self.assertIn("restore the attribute", problems[0])

    def test_a_function_built_into_two_targets_has_one_attribute_and_a_row_per_target(self):
        functions = [("crates/ruster-client-render/src/gfx/sunrise_fan.rs", 186, "angular", {"ruster-client-render"})]
        rows = [row("ruster-client-render", "gfx::sunrise_fan::tests::angular"),
                row("ruster-client-render", "sunrise_fan::tests::angular", "test:sunrise_shader")]
        self.assertEqual(check.source_problems(rows, functions), [])

    def test_a_shared_source_folder_belongs_to_both_packages(self):
        owners = check.source_packages()
        self.assertEqual(owners["crates/ruster-client"], self.CLIENT)
        functions = [("crates/ruster-client/src/save.rs", 3, "slow", self.CLIENT)]
        self.assertEqual(check.source_problems([row("ruster-client-lib", "save::tests::slow")], functions), [])
        self.assertEqual(len(check.source_problems([row("ruster-world", "save::tests::slow")], functions)), 2)



class LauncherDailyRows(unittest.TestCase):
    """The launcher is its own workspace: its daily rows run from launcher/ in the daily-rows leg, and both static
    checks read its sources. No launcher test carries the mark yet, so these use a synthetic row."""

    def test_a_launcher_row_names_a_launcher_target_and_runs_in_the_daily_rows_leg(self):
        targets = ignored_shards.workspace_targets()
        self.assertTrue({"lib", "bin:ruster-launcher", "test:storage"} <= targets["ruster-launcher"])
        rows = [row("ruster-launcher", "logs::each_command_logs_its_time", "test:logs")]
        self.assertEqual(check.daily_problems(rows, targets, FULL), [])
        self.assertEqual(ignored_tests.daily_rows_groups(rows),
                         {("ruster-launcher", "test:logs"): ["logs::each_command_logs_its_time"]})
        # Its own leg: the game's daily-rows leg does not build the launcher's workspace.
        self.assertEqual(ignored_shards.daily_rows_leg("ruster-launcher"), "daily-rows-launcher")
        missing = check.daily_problems(rows, targets, [*ignored_shards.expand(ignored_shards.SHARDS), ignored_shards.DAILY_ROWS])
        self.assertIn("no leg runs it (the daily-rows-launcher leg is missing)", missing[0])

    def test_launcher_sources_are_read_for_the_attribute_both_ways(self):
        self.assertEqual(ignored_shards.workspace_members()["ruster-launcher"], ("launcher", "launcher"))
        self.assertEqual(check.source_packages()["launcher"], {"ruster-launcher"})
        functions = [("launcher/tests/logs.rs", 12, "each_command_logs_its_time", {"ruster-launcher"})]
        self.assertEqual(check.source_problems([row("ruster-launcher", "each_command_logs_its_time", "test:logs")],
                                               functions), [])
        self.assertIn("no daily row of ruster-launcher names it", check.source_problems([], functions)[0])

    def test_the_game_boot_check_reads_launcher_sources(self):
        boot = importlib.util.spec_from_file_location("check_game_boot_tests", ROOT / "tools/ci/check_game_boot_tests.py")
        module = importlib.util.module_from_spec(boot)
        boot.loader.exec_module(module)
        sources = module.tracked_sources()
        self.assertIn("launcher/src/main.rs", sources)
        self.assertIn("crates/ruster-core/src/lib.rs", sources)



class RowlessIgnores(unittest.TestCase):
    """An #[ignore]d test no daily shard runs needs a row of some mark; in a shard's own targets it runs anyway."""

    def ignored(self, path, packages, kind, name="slow"):
        return (path, 7, name, packages, kind, False)

    def test_only_tests_no_shard_runs_need_a_row(self):
        functions = [self.ignored("crates/ruster-world/src/a.rs", {"ruster-world"}, "lib"),
                     self.ignored("crates/ruster-client/src/game/b.rs", {"ruster-client", "ruster-client-lib"}, "bin"),
                     self.ignored("crates/ruster-world/tests/c.rs", {"ruster-world"}, "test"),
                     self.ignored("crates/ruster-core/src/d.rs", {"ruster-core"}, "lib"),
                     self.ignored("launcher/src/e.rs", {"ruster-launcher"}, "lib")]
        problems = check.rowless_problems([], functions)
        self.assertEqual([problem.split(":", 1)[0] for problem in problems],
                         ["crates/ruster-world/tests/c.rs", "crates/ruster-core/src/d.rs", "launcher/src/e.rs"])
        self.assertIn("runs nowhere", problems[0])
        self.assertIn("manual-PACKAGE.txt", problems[0])
        rows = [ignored_tests.Row("ruster-world", "it::slow", "by-hand", "manual", "manual-ruster-world.txt"),
                ignored_tests.Row("ruster-core", "d::slow", "#12", None, "issue-12.txt"),
                row("ruster-launcher", "e::tests::slow")]
        self.assertEqual(check.rowless_problems(rows, functions), [])

    def test_where_a_source_file_builds(self):
        self.assertEqual([check.target_kind("crates/x", path) for path in (
            "crates/x/src/lib.rs", "crates/x/src/main.rs", "crates/x/src/bin/tool.rs", "crates/x/tests/it.rs",
            "crates/x/examples/probe.rs", "crates/x/src/a/tests.rs")], ["lib", "bin", "bin", "test", "example", "lib"])



class WindowsDailyTests(unittest.TestCase):
    def test_the_windows_daily_job_runs_exactly_the_packages_daily_rows(self):
        rows = [row("ruster-mod-package", "b::slow"), row("ruster-mod-package", "a::slow"),
                row("ruster-mod-package", "it::slow", "test:it"), row("ruster-world", "c::slow")]
        with unittest.mock.patch.object(ignored_tests, "daily_rows", return_value=rows):
            self.assertEqual(ignored_tests.daily_tests("ruster-mod-package", "lib"), ["a::slow", "b::slow"])
        printed = subprocess.run([sys.executable, str(ROOT / "tools/ci/ignored_tests.py"), "--daily-tests",
                                  "ruster-mod-package", "lib"], capture_output=True, text=True, check=True).stdout
        self.assertIn("holder::tests::private_version_is_refused_before_normal_startup", printed.split())
        self.assertNotIn("holder::game_entry::tests::write_missing_registration_actor", printed.split())
        # No rows: no output at all, not one empty name.
        empty = subprocess.run([sys.executable, str(ROOT / "tools/ci/ignored_tests.py"), "--daily-tests",
                                "no-such-package", "lib"], capture_output=True, text=True, check=True).stdout
        self.assertEqual(empty, "")


if __name__ == "__main__":
    unittest.main()
