"""Tests for the read-only Q3 data audit using synthetic files only."""
from __future__ import annotations

import tempfile
import unittest
from contextlib import redirect_stderr
from io import StringIO
from pathlib import Path

import audit_donnees


class DataAuditTest(unittest.TestCase):
    def make_fixture(self, root: Path) -> tuple[Path, Path]:
        cache = root / "cache"
        repo = root / "repo"
        (cache / "tables").mkdir(parents=True)
        (cache / "lang").mkdir()
        (cache / "textures").mkdir()
        (cache / "meta").mkdir()
        (cache / "amz").mkdir()
        (repo / "crates/reborn-formats/src").mkdir(parents=True)
        (repo / "crates/reborn-core/src").mkdir(parents=True)
        (repo / "crates/reborn-app/src").mkdir(parents=True)
        (repo / "tools").mkdir()
        (cache / "tables/21_000.bin").write_bytes(b"synthetic table bytes")
        (cache / "tables/21_006.bin").write_bytes(b"synthetic unknown bytes")
        (cache / "lang/synthetic.bin").write_bytes(b"synthetic language bytes")
        (cache / "textures/synthetic.png").write_bytes(b"synthetic image bytes")
        (cache / "meta/synthetic.bin").write_bytes(b"synthetic metadata bytes")
        (cache / "amz/synthetic.data").write_bytes(b"synthetic extracted bytes")
        (repo / "crates/reborn-formats/src/tables.rs").write_text(
            "pub fn parse_indexed_floats(data: &[u8]) {}\n"
            "#[cfg(test)] mod tests { #[test] fn parses_fixture() {} }\n",
            encoding="utf-8",
        )
        (cache / "index.json").write_text(
            '{"tables":[{"output":"tables/21_000.bin"},{"output":"tables/21_006.bin"}],'
            '"lang":["lang/synthetic.bin"],"textures":[{"output":"textures/synthetic.png"}]}',
            encoding="utf-8",
        )
        return cache, repo

    def test_reports_file_presence_parser_and_unmapped_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cache, repo = self.make_fixture(root)
            before = sorted(
                (str(path.relative_to(cache)), path.read_bytes())
                for path in cache.rglob("*")
                if path.is_file()
            )

            report = audit_donnees.audit(cache, repo)

            self.assertIn("Tables 21_000..21_030: 2/31 présentes", report)
            self.assertIn("21_000: parse_indexed_floats", report)
            self.assertIn("1 test(s) source", report)
            self.assertIn("21_006: aucun parseur table identifié", report)
            self.assertIn("Round-trip des tables démontré: 0/31", report)
            self.assertNotIn("synthetic table bytes", report)
            after = sorted(
                (str(path.relative_to(cache)), path.read_bytes())
                for path in cache.rglob("*")
                if path.is_file()
            )
            self.assertEqual(after, before)

    def test_reports_index_mismatch_without_exposing_file_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cache, repo = self.make_fixture(root)
            (cache / "lang/unindexed.bin").write_bytes(b"synthetic")

            report = audit_donnees.audit(cache, repo)

            self.assertIn("index/lang: 0 sortie(s) absente(s), 1 fichier(s) non indexé(s)", report)
            self.assertNotIn("unindexed.bin", report)

    def test_missing_cache_returns_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            missing = Path(tmp) / "missing"
            with redirect_stderr(StringIO()):
                self.assertEqual(
                    audit_donnees.main(["--cache", str(missing), "--repo-root", tmp]),
                    2,
                )


if __name__ == "__main__":
    unittest.main()
