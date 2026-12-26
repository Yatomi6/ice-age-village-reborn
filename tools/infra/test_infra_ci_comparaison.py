import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "tools" / "infra" / "ci_comparaison.py"
sys.path.insert(0, str(ROOT / "tools"))
from playthrough_scenarios import write_png


class CiComparisonTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.data = self.root / "local-data"
        self.data.mkdir()
        self.output = self.root / "reports"

    def tearDown(self):
        self.temp.cleanup()

    def run_report(self, manifest, **extra_env):
        env = dict(os.environ, IAV_VALIDATION_MANIFEST=str(manifest),
                   IAV_CI_REPORT_DIR=str(self.output), **extra_env)
        return subprocess.run([sys.executable, str(SCRIPT)], capture_output=True,
                              text=True, env=env, check=False)

    def test_skips_cleanly_without_local_manifest(self):
        result = self.run_report(self.data / "missing.json")
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads((self.output / "report.json").read_text())
        self.assertEqual(report["status"], "skipped")
        self.assertIn("no local V6 manifest", (self.output / "summary.md").read_text())

    def test_runs_each_profile_and_reports_baseline_trend(self):
        original = self.data / "original.png"
        reborn = self.data / "reborn.png"
        write_png(original, 1, 1, bytes([0, 0, 0]))
        write_png(reborn, 1, 1, bytes([10, 0, 0]))
        manifest = self.data / "suite.json"
        manifest.write_text(json.dumps({
            "profiles": {
                "strict": {"threshold": 0},
                "relaxed": {"threshold": 10},
            },
            "scenarios": [{
                "name": "synthetic-case",
                "original": original.name,
                "reborn": reborn.name,
            }],
        }))
        baseline = self.data / "baseline.json"
        baseline.write_text(json.dumps({
            "scenarios": [{"name": "synthetic-case", "status": "pass"}],
        }))

        result = self.run_report(manifest, IAV_VALIDATION_BASELINE=str(baseline))

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        report = json.loads((self.output / "report.json").read_text())
        by_name = {profile["name"]: profile["report"] for profile in report["profiles"]}
        self.assertEqual(by_name["strict"]["status"], "fail")
        self.assertEqual(by_name["strict"]["baseline"]["status"], "regressed")
        self.assertEqual(by_name["relaxed"]["status"], "pass")
        self.assertEqual(by_name["relaxed"]["baseline"]["status"], "ok")
        summary = (self.output / "summary.md").read_text()
        self.assertIn("strict", summary)
        self.assertIn("1 regressions", summary)
        self.assertTrue(all((self.output / profile["markdown"]).is_file()
                            for profile in report["profiles"]))

    def test_rejects_capture_paths_inside_repository(self):
        manifest = self.root / "suite.json"
        manifest.write_text(json.dumps({
            "scenarios": [{
                "name": "unsafe",
                "original": str(ROOT / "README.md"),
                "reborn": str(self.data / "reborn.png"),
            }],
        }))

        result = self.run_report(manifest)

        self.assertEqual(result.returncode, 2)
        report = json.loads((self.output / "report.json").read_text())
        self.assertEqual(report["status"], "error")
        self.assertIn("outside the Git repository", report["error"])


if __name__ == "__main__":
    unittest.main()
