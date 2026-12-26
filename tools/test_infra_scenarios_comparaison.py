"""Offline CLI tests for the V6 comparison helpers (synthetic images only)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from compare_captures import read_png, write_png


SCRIPT = Path(__file__).resolve().with_name("playthrough_scenarios.py")


class ComparisonSuiteTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.orig = self.root / "orig"
        self.client = self.root / "client"
        self.orig.mkdir()
        self.client.mkdir()
        self.a = self.orig / "a.png"
        self.b = self.client / "b.png"
        self.c = self.orig / "c.png"
        write_png(self.a, 2, 1, bytes([30, 60, 90] * 2))
        write_png(self.b, 2, 1, bytes([38, 60, 90, 30, 51, 90]))
        write_png(self.c, 2, 1, bytes([30, 60, 90] * 2))
        self.manifest = self.root / "suite.json"

    def write(self, data):
        self.manifest.write_text(json.dumps(data), encoding="utf-8")

    def cli(self, code, *args):
        run = subprocess.run([sys.executable, SCRIPT, *args],
                             cwd=self.root, capture_output=True, text=True)
        self.assertEqual(run.returncode, code, run.stdout + run.stderr)
        self.assertEqual(run.stderr, "")
        report = json.loads(run.stdout)
        self.assertEqual(report["status"], ("pass", "fail", "error")[code])
        return report

    def suite(self, scenarios, defaults=None, profiles=None):
        data = {"scenarios": scenarios}
        if defaults is not None:
            data["defaults"] = defaults
        if profiles is not None:
            data["profiles"] = profiles
        return data

    def step(self, name, original="orig/a.png", reborn="client/b.png", **extra):
        return {"name": name, "original": original, "reborn": reborn, **extra}

    def test_markdown_summary_by_screen_and_escaping(self):
        self.write(self.suite([
            self.step("village|hud", screen="02 — HUD village", crop=[0, 0, 1, 1]),
            self.step("titre", original="orig/c.png", reborn="orig/c.png",
                      screen="01 — Titre"),
            self.step("village strict", screen="02 — HUD village"),
            self.step("sans ecran"),
        ]))
        markdown = self.root / "summary.md"
        report = self.cli(1, str(self.manifest), "--markdown", str(markdown))
        text = markdown.read_text(encoding="utf-8")
        self.assertEqual(report["scenarios"][0]["screen"], "02 — HUD village")
        self.assertIsNone(report["scenarios"][3]["screen"])
        self.assertIn("# Validation scenarios report", text)
        self.assertIn("- Status: `fail`", text)
        self.assertIn("4 total, 2 pass, 2 fail, 0 error", text)
        self.assertEqual(text.count("## Scenarios by screen"), 1)
        self.assertLess(text.index("### 02 — HUD village"), text.index("### 01 — Titre"))
        self.assertLess(text.index("### 01 — Titre"), text.index("### Ungrouped"))
        self.assertIn("village\\|hud", text)
        self.assertIn("| 0,0,1,1 |", text)
        self.assertIn("| titre | pass | 0 | 0.0 | 0.0 | inf |", text)
        self.assertTrue(text.endswith("\n"))
        self.cli(1, str(self.manifest), "--markdown", str(markdown))
        self.assertEqual(markdown.read_text(encoding="utf-8"), text)
        report = self.cli(2, str(self.manifest), "--markdown", str(markdown),
                          "--report", str(markdown))
        self.assertIn("output paths must differ", report["error"])
        report = self.cli(2, str(self.manifest), "--markdown", str(self.manifest))
        self.assertIn("overwrite the manifest", report["error"])
        self.assertEqual(json.loads(self.manifest.read_text(encoding="utf-8"))["scenarios"][0]["name"],
                         "village|hud")

    def test_markdown_lists_errors_and_escaping_only_for_cells(self):
        self.write(self.suite([
            self.step("missing", original="nope.png"),
            {"name": "bad\nname", "original": "orig/a.png", "reborn": "orig/c.png",
             "screen": "06|Collections"},
        ]))
        markdown = self.root / "summary.md"
        self.cli(2, str(self.manifest), "--markdown", str(markdown))
        text = markdown.read_text(encoding="utf-8")
        self.assertIn("### 06\\|Collections", text)
        self.assertIn("| error |", text)
        self.assertIn("### Ungrouped", text)
        self.assertIn("| Error |", text)

    def test_profiles_defaults_and_overrides(self):
        self.write(self.suite(
            [
                self.step("default", profile="strict"),
                self.step("tolerant", profile="tolerant"),
                self.step("override", profile="strict", threshold=9,
                          max_diff_ratio=0.5),
                self.step("implicit"),
            ],
            defaults={"threshold": 8, "max_diff_ratio": 0.0},
            profiles={
                "strict": {"threshold": 0, "max_diff_ratio": 0.0},
                "tolerant": {"threshold": 9, "max_diff_ratio": 1.0,
                             "crop": [0, 0, 1, 1]},
            },
        ))
        report = self.cli(1, str(self.manifest))
        by_name = {s["name"]: s for s in report["scenarios"]}
        self.assertEqual(by_name["default"]["threshold"], 0)
        self.assertEqual(by_name["default"]["status"], "fail")
        self.assertEqual(by_name["tolerant"]["threshold"], 9)
        self.assertEqual(by_name["tolerant"]["crop"], [0, 0, 1, 1])
        self.assertEqual(by_name["tolerant"]["status"], "pass")
        self.assertEqual(by_name["override"]["threshold"], 9)
        self.assertEqual(by_name["override"]["max_diff_ratio"], 0.5)
        self.assertEqual(by_name["override"]["status"], "pass")
        self.assertEqual(by_name["implicit"]["threshold"], 8)
        self.assertEqual(by_name["implicit"]["status"], "fail")
        report = self.cli(1, str(self.manifest), "--profile", "tolerant")
        by_name = {s["name"]: s for s in report["scenarios"]}
        self.assertEqual(by_name["implicit"]["threshold"], 9)
        self.assertEqual(by_name["implicit"]["status"], "pass")
        self.assertEqual(by_name["default"]["threshold"], 0)
        self.assertEqual(by_name["default"]["status"], "fail")
        report = self.cli(2, str(self.manifest), "--profile", "missing")
        self.assertIn("unknown profile", report["error"])

    def test_invalid_profiles(self):
        valid = self.step("s", original="orig/a.png", reborn="orig/c.png")
        invalid = [
            self.suite([valid], profiles=[]),
            self.suite([valid], profiles={"": {}}),
            self.suite([valid], profiles={"p": {"extra": 1}}),
            self.suite([valid], profiles={"p": {"profile": "p"}}),
            self.suite([dict(valid, profile="missing")], profiles={"p": {}}),
            self.suite([dict(valid, profile=" ")])
        ]
        for data in invalid:
            with self.subTest(data=data):
                self.write(data)
                self.cli(2, str(self.manifest))
        self.write(self.suite([valid]))
        self.cli(2, str(self.manifest), "--profile", "strict")

    def test_baseline_detects_regressions_and_changes(self):
        self.write(self.suite([
            self.step("stable", original="orig/c.png", reborn="orig/c.png"),
            self.step("failing"),
        ]))
        baseline = self.root / "baseline.json"
        self.cli(1, str(self.manifest), "--report", str(baseline))
        report = self.cli(1, str(self.manifest), "--baseline", str(baseline))
        self.assertEqual(report["baseline"]["status"], "ok")
        self.assertEqual(report["baseline"]["regressions"], [])
        self.assertEqual(report["baseline"]["added"], [])
        self.assertEqual(report["baseline"]["removed"], [])

        self.write(self.suite([
            self.step("stable", original="orig/a.png", reborn="client/b.png"),
            self.step("fixed", original="orig/a.png", reborn="orig/c.png"),
        ]))
        markdown = self.root / "summary.md"
        report = self.cli(1, str(self.manifest), "--baseline", str(baseline),
                          "--markdown", str(markdown))
        self.assertEqual(report["baseline"]["status"], "regressed")
        self.assertEqual(report["baseline"]["regressions"], [
            {"name": "stable", "previous": "pass", "current": "fail"}])
        self.assertEqual(report["baseline"]["added"], ["fixed"])
        self.assertEqual(report["baseline"]["removed"], ["failing"])
        text = markdown.read_text(encoding="utf-8")
        self.assertIn("## Baseline", text)
        self.assertIn("- Result: `regressed`", text)
        self.assertIn("Regression: `stable` (pass -> fail)", text)
        self.assertIn("- Added: `fixed`", text)
        self.assertIn("- Removed: `failing`", text)

        # A passing suite that regresses exits with code 1.
        self.write(self.suite([
            self.step("stable", original="orig/c.png", reborn="orig/c.png")]))
        self.cli(0, str(self.manifest), "--report", str(baseline))
        self.write(self.suite([self.step("stable")]))
        report = self.cli(1, str(self.manifest), "--baseline", str(baseline))
        self.assertEqual(report["baseline"]["status"], "regressed")

    def test_baseline_errors_and_output_protection(self):
        self.write(self.suite([self.step("stable")]))
        report_file = self.root / "report.json"
        self.cli(1, str(self.manifest), "--report", str(report_file))
        report = self.cli(2, str(self.manifest), "--baseline", str(report_file),
                          "--report", str(report_file))
        self.assertIn("overwrite an input", report["error"])
        for content in ("{bad", "[]", "{\"scenarios\":[{}]}",
                        "{\"scenarios\":[{\"name\":\"s\",\"status\":\"ok\"}]}",
                        "{\"scenarios\":[{\"name\":\"s\",\"status\":\"pass\"},"
                        "{\"name\":\"s\",\"status\":\"pass\"}]}"):
            with self.subTest(content=content):
                bad = self.root / "bad-baseline.json"
                bad.write_text(content, encoding="utf-8")
                report = self.cli(2, str(self.manifest), "--baseline", str(bad))
                self.assertIn("baseline", report["error"])
        report = self.cli(2, str(self.manifest), "--baseline", str(self.root / "nope.json"))
        self.assertEqual(report["status"], "error")

    def test_archive_references_outside_git_and_idempotent(self):
        self.write(self.suite([
            self.step("menu/principal", screen="08 — Menu",
                      original="orig/c.png", reborn="client/b.png"),
        ]))
        archive = self.root / "local-archive"
        report = self.cli(1, str(self.manifest), "--archive", str(archive))
        self.assertEqual(report["status"], "fail")
        index = json.loads((archive / "archive.json").read_text(encoding="utf-8"))
        self.assertEqual(index["schema"], 1)
        self.assertEqual(index["manifest"], "manifest.json")
        self.assertEqual([c["file"] for c in index["captures"]],
                         ["original/01-menu_principal.png", "reborn/01-menu_principal.png"])
        self.assertEqual(read_png(archive / "original/01-menu_principal.png"),
                         read_png(self.c))
        self.assertEqual(read_png(archive / "reborn/01-menu_principal.png"),
                         read_png(self.b))
        self.assertEqual((archive / "manifest.json").read_bytes(),
                         self.manifest.read_bytes())
        for capture in index["captures"]:
            self.assertEqual(len(capture["sha256"]), 64)
        before = (archive / "archive.json").read_text(encoding="utf-8")
        self.cli(1, str(self.manifest), "--archive", str(archive))
        self.assertEqual((archive / "archive.json").read_text(encoding="utf-8"), before)

        write_png(self.b, 2, 1, bytes([1, 2, 3] * 2))
        report = self.cli(2, str(self.manifest), "--archive", str(archive))
        self.assertIn("refusing to overwrite", report["error"])

    def test_archive_refuses_git_and_output_collisions(self):
        self.write(self.suite([self.step("same", original="orig/c.png",
                                         reborn="orig/c.png")]))
        repo = self.root / "inside" / ".git"
        repo.mkdir(parents=True)
        report = self.cli(2, str(self.manifest), "--archive", str(repo.parent / "captures"))
        self.assertIn("outside a Git repository", report["error"])
        report = self.cli(2, str(self.manifest), "--archive", str(self.manifest))
        self.assertIn("overwrite the manifest", report["error"])
        report = self.cli(2, str(self.manifest), "--archive", str(self.root / "same"),
                          "--report", str(self.root / "same"))
        self.assertIn("output paths must differ", report["error"])


if __name__ == "__main__":
    unittest.main()
