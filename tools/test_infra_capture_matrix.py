"""Tests synthétiques de tools/ui_capture_matrix.py (aucune capture réelle requise)."""
from __future__ import annotations

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import ui_capture_matrix as cm  # noqa: E402


def quiet(func, *args, **kwargs):
    """Exécute une fonction en capturant stdout et stderr."""
    out = io.StringIO()
    err = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = func(*args, **kwargs)
    return code, out.getvalue(), err.getvalue()


class FakeCaptures:
    """Dossier temporaire privé de captures factices (jamais le vrai dossier)."""

    def __init__(self, count: int = 28, *, order: list[int] | None = None):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        files = cm.expected_files()[:count]
        if order is not None:
            files = [cm.expected_files()[i] for i in order]
        for name in files:
            (self.dir / name).write_bytes(b"")

    def add(self, name: str, data: bytes = b"") -> Path:
        path = self.dir / name
        path.write_bytes(data)
        return path

    def remove(self, index: int) -> None:
        (self.dir / cm.expected_files()[index]).unlink()

    def close(self) -> None:
        self.tmp.cleanup()


class CatalogueTests(unittest.TestCase):
    def test_expected_catalogue_is_stable(self):
        files = cm.expected_files()
        self.assertEqual(len(files), cm.EXPECTED_COUNT)
        self.assertEqual(len(set(files)), cm.EXPECTED_COUNT)
        self.assertEqual([r["num"] for r in cm.CAPTURES], list(range(1, 29)))
        self.assertEqual(
            [r["time"] for r in cm.CAPTURES],
            sorted(r["time"] for r in cm.CAPTURES),
        )
        self.assertEqual(len({r["time"] for r in cm.CAPTURES}), cm.EXPECTED_COUNT)

    def test_every_capture_entry_is_well_formed(self):
        for row in cm.CAPTURES:
            self.assertTrue(row["file"].startswith("screenshot-2026-12-26_"), row)
            self.assertIn(row["status"], cm.STATUSES, row["num"])
            self.assertTrue(row["screen"])
            self.assertTrue(row["family"])
            self.assertTrue(row["modules"])
            self.assertTrue(row["shortcuts"])
            self.assertTrue(row["states"])
            self.assertTrue(row["lang"])
            self.assertTrue(row["check"])
            self.assertEqual(row["source"].endswith(f"#{row['num']}"), True)

    def test_uncovered_entries_use_valid_statuses(self):
        self.assertTrue(cm.UNCOVERED_SCREENS)
        for item in cm.UNCOVERED_SCREENS:
            self.assertIn(item["status"], cm.STATUSES, item["screen"])
            self.assertTrue(item["modules"])
            self.assertTrue(item["note"])

    def test_hidden_screens_are_listed(self):
        screens = " ".join(item["screen"].lower() for item in cm.UNCOVERED_SCREENS)
        for needle in ("options", "succès", "carte", "tutoriel", "survol"):
            self.assertIn(needle, screens)

    def test_all_four_statuses_are_used(self):
        used = {row["status"] for row in cm.CAPTURES}
        used |= {item["status"] for item in cm.UNCOVERED_SCREENS}
        self.assertEqual(used, set(cm.STATUSES))


class ScanTests(unittest.TestCase):
    def setUp(self):
        self.fake = FakeCaptures()

    def tearDown(self):
        self.fake.close()

    def test_nominal_count_matches(self):
        scan = cm.scan_captures(self.fake.dir)
        self.assertTrue(scan["exists"])
        self.assertEqual(scan["png"], cm.EXPECTED_COUNT)
        self.assertEqual(len(scan["matched"]), cm.EXPECTED_COUNT)
        self.assertEqual(scan["missing"], [])
        self.assertEqual(scan["extra"], [])
        self.assertEqual(scan["unexpected"], [])
        report = cm.build_report(self.fake.dir, scan)
        self.assertTrue(report["complete"])
        self.assertFalse(cm.has_mismatch(report))

    def test_missing_capture_detected(self):
        self.fake.remove(3)
        self.fake.remove(20)
        report = cm.build_report(self.fake.dir)
        self.assertFalse(report["complete"])
        self.assertEqual(
            [n for n in report["found"]["missing"]],
            [cm.expected_files()[3], cm.expected_files()[20]],
        )
        self.assertEqual(report["found"]["matched"], cm.EXPECTED_COUNT - 2)
        present = {r["num"]: r["present"] for r in report["rows"]}
        self.assertFalse(present[4])
        self.assertFalse(present[21])
        self.assertTrue(present[1])

    def test_extra_capture_detected(self):
        self.fake.add("screenshot-2026-12-26_22-11-00-1-default.png")
        report = cm.build_report(self.fake.dir)
        self.assertFalse(report["complete"])
        self.assertEqual(
            report["found"]["extra"],
            ["screenshot-2026-12-26_22-11-00-1-default.png"],
        )
        self.assertEqual(report["found"]["unexpected"], [])
        self.assertEqual(report["found"]["matched"], cm.EXPECTED_COUNT)

    def test_unexpected_names_detected_and_non_png_ignored(self):
        self.fake.add("capture-1.png")
        self.fake.add("notes.txt", b"pas une capture")
        report = cm.build_report(self.fake.dir)
        self.assertEqual(report["found"]["unexpected"], ["capture-1.png"])
        self.assertEqual(report["found"]["extra"], [])
        self.assertFalse(report["complete"])

    def test_empty_directory_reports_all_missing(self):
        with tempfile.TemporaryDirectory() as tmp:
            report = cm.build_report(Path(tmp))
        self.assertTrue(report["found"]["exists"])
        self.assertEqual(report["found"]["png"], 0)
        self.assertEqual(len(report["found"]["missing"]), cm.EXPECTED_COUNT)
        self.assertFalse(report["complete"])

    def test_missing_directory_reports_absent(self):
        with tempfile.TemporaryDirectory() as tmp:
            absent = Path(tmp) / "inexistant"
            report = cm.build_report(absent)
        self.assertFalse(report["found"]["exists"])
        self.assertEqual(len(report["found"]["missing"]), cm.EXPECTED_COUNT)


class OutputTests(unittest.TestCase):
    def setUp(self):
        self.fake = FakeCaptures()

    def tearDown(self):
        self.fake.close()

    def test_markdown_is_reproducible(self):
        first = cm.render_markdown(cm.build_report(self.fake.dir))
        second = cm.render_markdown(cm.build_report(self.fake.dir))
        self.assertEqual(first, second)

    def test_output_ignores_creation_order(self):
        shuffled = FakeCaptures(order=list(reversed(range(28))))
        try:
            a = cm.render_json(cm.build_report(self.fake.dir))
            b = cm.render_json(cm.build_report(shuffled.dir))
        finally:
            shuffled.close()
        # Les deux dossiers diffèrent par leur chemin : comparer le reste.
        ja = json.loads(a)
        jb = json.loads(b)
        for payload in (ja, jb):
            payload.pop("capture_dir")
        self.assertEqual(ja, jb)
        self.assertEqual(
            [r["num"] for r in ja["rows"]], list(range(1, 29))
        )

    def test_markdown_sections_and_rows(self):
        report = cm.build_report(self.fake.dir)
        markdown = cm.render_markdown(report)
        for heading in (
            "## 1. Vérification des captures",
            "## 2. Matrice captures ↔ écrans",
            "## 3. Écrans hors des 28 captures",
            "## 4. Synthèse et légende",
        ):
            self.assertIn(heading, markdown)
        self.assertIn("| couvert |", markdown)
        self.assertIn("| partiel |", markdown)
        self.assertIn("| non couvert |", markdown)
        self.assertIn("| à confirmer |", markdown)
        for row in cm.CAPTURES:
            self.assertIn(f"| {row['num']} | {row['time']} | {row['screen']}", markdown)
        self.assertIn("Manquantes : aucune", markdown)

    def test_markdown_reports_missing_and_unexpected(self):
        self.fake.remove(0)
        self.fake.add("capture-1.png")
        markdown = cm.render_markdown(cm.build_report(self.fake.dir))
        self.assertIn("Manquantes :", markdown)
        self.assertIn(cm.expected_files()[0], markdown)
        self.assertIn("Noms inattendus :", markdown)
        self.assertIn("capture-1.png", markdown)

    def test_json_roundtrip_and_summary(self):
        report = cm.build_report(self.fake.dir)
        payload = cm.render_json(report)
        self.assertTrue(payload.endswith("\n"))
        parsed = json.loads(payload)
        self.assertEqual(parsed, report)
        self.assertEqual(parsed["expected"]["total"], 28)
        self.assertEqual(parsed["summary"]["captures"], 28)
        statuses = parsed["summary"]["statuses"]
        self.assertEqual(sum(statuses.values()), 28)
        self.assertEqual(set(statuses), set(cm.STATUSES))
        self.assertEqual(len(parsed["uncovered"]), len(cm.UNCOVERED_SCREENS))


class MainTests(unittest.TestCase):
    def setUp(self):
        self.fake = FakeCaptures()

    def tearDown(self):
        self.fake.close()

    def test_nominal_returns_zero(self):
        code, out, err = quiet(cm.main, [str(self.fake.dir)])
        self.assertEqual(code, 0)
        self.assertIn("# Matrice de contrôle visuel", out)
        self.assertIn("28/28 capture(s) appariée(s)", err)

    def test_strict_returns_one_on_missing(self):
        self.fake.remove(5)
        code, _, _ = quiet(cm.main, [str(self.fake.dir), "--strict"])
        self.assertEqual(code, 1)
        code, _, _ = quiet(cm.main, [str(self.fake.dir)])
        self.assertEqual(code, 0)

    def test_strict_returns_one_on_extra(self):
        self.fake.add("screenshot-2026-12-26_22-11-00-1-default.png")
        code, _, _ = quiet(cm.main, [str(self.fake.dir), "--strict"])
        self.assertEqual(code, 1)

    def test_missing_directory_returns_two(self):
        absent = self.fake.dir / "vide"
        code, _, _ = quiet(cm.main, [str(absent)])
        self.assertEqual(code, 2)

    def test_writes_markdown_and_json(self):
        md = self.fake.dir / "out.md"
        js = self.fake.dir / "out.json"
        code, _, _ = quiet(
            cm.main,
            ["--capture-dir", str(self.fake.dir), "--md", str(md), "--json", str(js)],
        )
        self.assertEqual(code, 0)
        self.assertIn("Matrice de contrôle visuel", md.read_text(encoding="utf-8"))
        payload = json.loads(js.read_text(encoding="utf-8"))
        self.assertEqual(payload["capture_dir"], str(self.fake.dir))
        self.assertTrue(payload["complete"])

    def test_list_captures(self):
        code, out, _ = quiet(cm.main, ["--list-captures"])
        self.assertEqual(code, 0)
        lines = out.strip().splitlines()
        self.assertEqual(len(lines), cm.EXPECTED_COUNT)
        self.assertTrue(lines[0].startswith("1\t22:03:58\t"))

    def test_no_cache_or_home_dependency(self):
        with tempfile.TemporaryDirectory() as home:
            previous = os.environ.get("HOME")
            os.environ["HOME"] = home
            try:
                report = cm.build_report(self.fake.dir)
                payload = cm.render_json(report)
            finally:
                if previous is None:
                    os.environ.pop("HOME", None)
                else:
                    os.environ["HOME"] = previous
            self.assertNotIn(home, payload)
            self.assertEqual(list(Path(home).iterdir()), [])
        self.assertFalse(report["capture_dir"].startswith(str(Path.cwd() / "tools")))

    def test_default_capture_dir_is_not_versioned(self):
        repo = Path(__file__).resolve().parent.parent
        default = cm.DEFAULT_CAPTURE_DIR
        self.assertTrue(str(default).endswith("/screenshots"))
        self.assertNotEqual(default, repo)
        if default == repo / "screenshots" or repo in default.parents:
            ignore = (repo / ".gitignore").read_text(encoding="utf-8").splitlines()
            self.assertIn("screenshots/", ignore)
        else:
            self.assertNotIn(repo, default.parents)


if __name__ == "__main__":
    unittest.main()
