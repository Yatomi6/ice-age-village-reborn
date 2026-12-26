"""Offline CLI tests with temporary synthetic screenshots."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from compare_captures import read_png, write_png


SCRIPT = Path(__file__).resolve().with_name("compare_captures.py")


class CaptureTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.a = self.root / "a.png"
        self.b = self.root / "b.png"
        write_png(self.a, 2, 1, bytes([30, 60, 90] * 2))
        write_png(self.b, 2, 1, bytes([38, 60, 90, 30, 51, 90]))

    def cli(self, code, *args):
        run = subprocess.run([sys.executable, SCRIPT, *args], cwd=self.root,
                             capture_output=True, text=True)
        self.assertEqual(run.returncode, code, run.stdout + run.stderr)
        self.assertEqual(run.stderr, "")
        data = json.loads(run.stdout)
        self.assertEqual(data["status"], ("pass", "fail", "error")[code])
        return data

    def test_identity(self):
        result = self.cli(0, self.a, self.a)
        self.assertEqual(result["psnr"], "inf")
        for field in ("mae", "diff_ratio", "diff_pixels", "max_diff"):
            self.assertEqual(result[field], 0)

    def test_threshold_and_diff_png(self):
        diff = self.root / "diff.png"
        result = self.cli(1, self.a, self.b, "--diff", diff)
        self.assertEqual(result["threshold"], 8)
        self.assertEqual(result["diff_pixels"], 1)
        self.assertEqual(result["diff_ratio"], 0.5)
        self.assertEqual(result["max_diff"], 9)
        self.assertEqual(result["mae"], 2.833)
        self.assertEqual(result["psnr"], 34.3)
        self.assertEqual(read_png(diff), (2, 1, bytes([10, 20, 30, 255, 0, 0])))
        self.cli(0, self.a, self.b, "--max-diff-ratio", "0.5")
        self.cli(0, self.a, self.b, "--threshold", "9")

    def test_ratio_before_rounding(self):
        write_png(self.a, 3, 1, bytes(9))
        write_png(self.b, 3, 1, bytes([255]) + bytes(8))
        result = self.cli(1, self.a, self.b, "--max-diff-ratio", "0.33333")
        self.assertEqual(result["diff_ratio"], 0.33333)

    def test_crop_and_size_mismatch(self):
        result = self.cli(0, self.a, self.b, "--crop", "0,0,1,1")
        self.assertEqual(result["width"], 1)
        self.assertEqual(result["max_diff"], 8)
        self.cli(1, self.a, self.b, "--crop", "1,0,1,1")
        write_png(self.b, 1, 1, bytes(3))
        mismatch = self.cli(1, self.a, self.b, "--crop", "0,0,1,1")
        self.assertEqual(mismatch["original"], [2, 1])
        self.assertEqual(mismatch["reborn"], [1, 1])

    def test_invalid_options(self):
        for option, value in (("--threshold", "-1"), ("--threshold", "256"),
                              ("--max-diff-ratio", "nan"), ("--max-diff-ratio", "1.1"),
                              ("--crop", "0,0,0,1"), ("--crop", "0,0,3,1"),
                              ("--crop", "1,2"), ("--crop", "x,y,w,h")):
            with self.subTest(value=value):
                self.cli(2, self.a, self.b, option, value)

    def test_invalid_inputs_and_alias(self):
        before = self.a.read_bytes()
        alias = self.root / "alias.png"
        alias.symlink_to(self.a)
        self.cli(2, self.a, self.b, "--diff", alias)
        self.assertEqual(self.a.read_bytes(), before)
        self.cli(2, self.a, "missing.png")
        for content in (b"invalid", before[:-1], before[:-5] + bytes(5)):
            self.b.write_bytes(content)
            self.cli(2, self.a, self.b)

    def test_scenario_order_relative_paths_and_exit_priority(self):
        folder = self.root / "steps"
        folder.mkdir()
        manifest = folder / "scenario.json"
        steps = [{"name": "z", "original": "../a.png", "reborn": "../b.png"},
                 {"name": "a", "original": "../a.png", "reborn": "../a.png"}]
        manifest.write_text(json.dumps(steps))
        args = ("--scenario", manifest)
        result = self.cli(1, *args)
        self.assertEqual(result, self.cli(1, *args))
        self.assertEqual([s["name"] for s in result["steps"]], ["z", "a"])
        self.assertEqual([s["status"] for s in result["steps"]], ["fail", "pass"])
        self.cli(0, *args, "--threshold", "9")
        steps.insert(0, dict(steps[0], name="missing", original="missing.png"))
        manifest.write_text(json.dumps(steps))
        result = self.cli(2, *args)
        self.assertEqual([s["status"] for s in result["steps"]], ["error", "fail", "pass"])
        for invalid in ([], [{}], steps * 2):
            manifest.write_text(json.dumps(invalid))
            self.cli(2, *args)


SCENARIO_SCRIPT = Path(__file__).resolve().with_name("playthrough_scenarios.py")


class ScenarioTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.a = self.root / "orig" / "a.png"
        self.b = self.root / "client" / "b.png"
        self.c = self.root / "orig" / "c.png"
        self.a.parent.mkdir()
        self.b.parent.mkdir()
        write_png(self.a, 2, 1, bytes([30, 60, 90] * 2))
        write_png(self.b, 2, 1, bytes([38, 60, 90, 30, 51, 90]))
        write_png(self.c, 2, 1, bytes([30, 60, 90] * 2))
        self.manifest = self.root / "suite.json"

    def write(self, data):
        if isinstance(data, str):
            self.manifest.write_text(data, encoding="utf-8")
        else:
            self.manifest.write_text(json.dumps(data), encoding="utf-8")

    def cli(self, code, *args):
        run = subprocess.run([sys.executable, SCENARIO_SCRIPT, *args],
                             cwd=self.root, capture_output=True, text=True)
        self.assertEqual(run.returncode, code, run.stdout + run.stderr)
        self.assertEqual(run.stderr, "")
        report = json.loads(run.stdout)
        self.assertEqual(report["status"], ("pass", "fail", "error")[code])
        return report, run.stdout

    def suite(self, scenarios, defaults=None):
        data = {"scenarios": scenarios}
        if defaults is not None:
            data["defaults"] = defaults
        return data

    def test_per_scenario_thresholds_summary_and_report_file(self):
        self.write(self.suite([
            {"name": "strict", "original": "orig/a.png", "reborn": "client/b.png"},
            {"name": "tolerant", "original": "orig/a.png", "reborn": "client/b.png",
             "threshold": 9, "max_diff_ratio": 0},
            {"name": "cropped", "original": "orig/a.png", "reborn": "client/b.png",
             "crop": [0, 0, 1, 1]},
            {"name": "identity", "original": "orig/c.png", "reborn": "orig/c.png"},
        ], {"threshold": 8, "max_diff_ratio": 0}))
        report_file = self.root / "report.json"
        report, stdout = self.cli(1, str(self.manifest), "--report", str(report_file))
        self.assertEqual(report_file.read_text(encoding="utf-8"), stdout)
        self.assertEqual(report["schema"], 1)
        self.assertEqual(report["summary"], {"total": 4, "pass": 3, "fail": 1, "error": 0})
        by_name = {s["name"]: s for s in report["scenarios"]}
        self.assertEqual(by_name["strict"]["status"], "fail")
        self.assertEqual(by_name["strict"]["diff_pixels"], 1)
        self.assertEqual(by_name["strict"]["threshold"], 8)
        self.assertEqual(by_name["tolerant"]["status"], "pass")
        self.assertEqual(by_name["tolerant"]["threshold"], 9)
        self.assertEqual(by_name["cropped"]["status"], "pass")
        self.assertEqual(by_name["cropped"]["width"], 1)
        self.assertEqual(by_name["cropped"]["crop"], [0, 0, 1, 1])
        self.assertEqual(by_name["identity"]["psnr"], "inf")
        self.assertEqual(self.cli(1, str(self.manifest))[1], stdout)

    def test_all_pass_and_defaults(self):
        self.write(self.suite([
            {"name": "same", "original": "orig/a.png", "reborn": "orig/c.png"},
        ]))
        report, _ = self.cli(0, str(self.manifest))
        self.assertEqual(report["summary"]["pass"], 1)
        self.assertEqual(report["scenarios"][0]["threshold"], 8)
        self.assertEqual(report["scenarios"][0]["max_diff_ratio"], 0)
        self.assertIsNone(report["scenarios"][0]["crop"])

    def test_missing_image_is_error_and_others_run(self):
        self.write(self.suite([
            {"name": "missing", "original": "nope.png", "reborn": "client/b.png"},
            {"name": "fails", "original": "orig/a.png", "reborn": "client/b.png"},
            {"name": "passes", "original": "orig/a.png", "reborn": "orig/c.png"},
        ]))
        report, _ = self.cli(2, str(self.manifest))
        self.assertEqual([s["status"] for s in report["scenarios"]],
                         ["error", "fail", "pass"])
        self.assertEqual(report["summary"], {"total": 3, "pass": 1, "fail": 1, "error": 1})
        self.assertIn("error", report["scenarios"][0])

    def test_size_mismatch_is_fail(self):
        small = self.root / "small.png"
        write_png(small, 1, 1, bytes(3))
        self.write(self.suite([
            {"name": "size", "original": "orig/a.png", "reborn": "small.png"},
        ]))
        report, _ = self.cli(1, str(self.manifest))
        step = report["scenarios"][0]
        self.assertEqual(step["status"], "fail")
        self.assertEqual(step["error"], "size mismatch")
        self.assertEqual(step["original"], [2, 1])
        self.assertEqual(step["reborn"], [1, 1])

    def test_invalid_manifests(self):
        valid_step = {"name": "s", "original": "orig/a.png", "reborn": "orig/c.png"}
        invalid = [
            [],
            {"scenarios": []},
            {"scenarios": [valid_step], "extra": 1},
            {"scenarios": [valid_step], "defaults": {"extra": 1}},
            {"scenarios": [valid_step, dict(valid_step)]},
            {"scenarios": [{k: v for k, v in valid_step.items() if k != "name"}]},
            {"scenarios": [dict(valid_step, name=" ")]},
            {"scenarios": [dict(valid_step, unknown=1)]},
            {"scenarios": [dict(valid_step, threshold=True)]},
            {"scenarios": [dict(valid_step, threshold=8.0)]},
            {"scenarios": [dict(valid_step, threshold=256)]},
            {"scenarios": [dict(valid_step, max_diff_ratio=1.01)]},
            {"scenarios": [dict(valid_step, max_diff_ratio=True)]},
            {"scenarios": [dict(valid_step, crop=[0, 0, 1])]},
            {"scenarios": [dict(valid_step, crop=[0, 0, 0, 1])]},
            {"scenarios": [dict(valid_step, crop=[-1, 0, 1, 1])]},
            {"scenarios": [dict(valid_step, crop=[0, 0, True, 1])]},
        ]
        for data in invalid:
            with self.subTest(data=data):
                self.write(data)
                report, _ = self.cli(2, str(self.manifest))
                self.assertNotIn("scenarios", report)
        self.write('{"defaults":{"max_diff_ratio":NaN},"scenarios":[]}')
        self.cli(2, str(self.manifest))
        self.write("{invalid")
        self.cli(2, str(self.manifest))
        self.write(self.suite([dict(valid_step, crop=[0, 0, 5, 1])]))
        report, _ = self.cli(2, str(self.manifest))
        self.assertEqual(report["summary"]["error"], 1)
        self.assertIn("out of bounds", report["scenarios"][0]["error"])

    def test_diff_dir_and_input_protection(self):
        self.write(self.suite([
            {"name": "menu/principal", "original": "orig/a.png", "reborn": "client/b.png"},
        ]))
        diff_dir = self.root / "diffs"
        report, _ = self.cli(1, str(self.manifest), "--diff-dir", str(diff_dir))
        self.assertEqual(report["scenarios"][0]["diff_pixels"], 1)
        diff_file = diff_dir / "01-menu_principal.png"
        self.assertEqual(read_png(diff_file), (2, 1, bytes([10, 20, 30, 255, 0, 0])))
        report, _ = self.cli(2, str(self.manifest), "--report", str(self.manifest))
        self.assertIn("overwrite the manifest", report["error"])
