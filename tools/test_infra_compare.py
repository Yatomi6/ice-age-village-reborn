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
