import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import audio_coverage as ac

TOOLS = Path(__file__).resolve().parent


class AudioCoverageTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.cache = self.root / "cache"
        self.audio = self.cache / "audio"
        self.tables = self.cache / "tables"
        self.amz = self.cache / "amz"
        for path in (self.audio, self.tables, self.amz):
            path.mkdir(parents=True)
        self.manifest = self.audio / "manifest.tsv"
        self.xml = (
            '<?xml version="1.0" ?>\r\n<soundpack>\r\n'
            '\t<sounds size="4">\r\n'
            '\t\t<sound label="sfx_beaver" filename="sfx_beaver.mpc" bank="ANIMAL"'
            ' bus="Master" group="sfx_3D" loop="no"/>\r\n'
            '\t\t<sound label="m_title" filename="m_title.mpc" bank="MUSIC"'
            ' bus="Master" group="m_env" loop="yes"/>\r\n'
            '\t\t<sound label="sfx_dup" filename="m_lose.mpc" bank="OBJECT"/>'
            '\r\n'
            '\t\t<sound label="m_lose" filename="m_lose.mpc" bank="MUSIC"/>'
            '\r\n'
            '\t\t<sound label="sfx_space " filename="sfx_space .mpc"'
            ' bank="UI"/>\r\n'
            '\t\t<sound label="m_water" filename="m_minigame_water.vxn"'
            ' bank="MUSIC"/>\r\n'
            '\t</sounds>\r\n'
            '\t<events size="1">\r\n'
            '\t\t<event label="evt" type="random"'
            ' value="sfx_beaver,sfx_absent"/>\r\n'
            '\t</events>\r\n'
            '</soundpack>\r\n'
        ).encode("utf-8")
        # Soundpack stored behind a small binary prefix, split in two chunks.
        blob = b"\x02\x00\x01\x00" + self.xml + b"PK\x03\x04tail"
        mid = len(blob) // 2
        (self.amz / "20.split_0001").write_bytes(blob[:mid])
        (self.amz / "20.split_0002").write_bytes(blob[mid:])
        for n in range(3, 7):
            (self.amz / f"20.split_{n:04d}").write_bytes(b"")

    def write_bank(self, rows, wav_names):
        lines = []
        for label, wav, loop, bus, bank, group in rows:
            lines.append("\t".join([label, wav, loop, bus, bank, group]))
        self.manifest.write_text("\n".join(lines) + "\n", encoding="utf-8")
        for name in wav_names:
            (self.audio / name).write_bytes(b"RIFF")

    def test_manifest_and_table_coverage(self):
        rows = [
            ("sfx_beaver", "sfx_beaver.wav", "no", "Master", "ANIMAL", "sfx_3D"),
            ("sfx_beaver", "sfx_beaver_2.wav", "no", "Master", "ANIMAL", "sfx_3D"),
            ("m_title", "m_title.wav", "yes", "Master", "MUSIC", "m_env"),
            ("sfx_unused", "sfx_unused.wav", "no", "Master", "UI", "sfx_ui"),
            ("sfx_extra", "sfx_extra.wav", "no", "Master", "", "extra"),
            ("sfx_ghost", "sfx_ghost.wav", "no", "Master", "UI", "sfx_ui"),
        ]
        wavs = ["sfx_beaver.wav", "m_title.wav", "sfx_unused.wav", "sfx_extra.wav",
                "sfx_orphan.wav"]
        self.write_bank(rows, wavs)
        # Table tokens: exact beaver, case-insensitive title, missing wolf.
        table = (b"\x03\x00ani_beaver\x00\x08\x00sfx_beaver\x00"
                 b"\x07\x00m_Title\x00\x09\x00sfx_wolf\x00sfx_wolf")
        (self.tables / "21_001.bin").write_bytes(table)

        report = ac.analyze(self.cache)
        man = report["manifest"]
        self.assertEqual(man["rows"], 6)
        self.assertEqual(man["wav_files"], 5)
        self.assertEqual(man["missing_wav"], ["sfx_beaver_2.wav", "sfx_ghost.wav"])
        self.assertEqual(man["orphan_wav"], ["sfx_orphan.wav"])
        self.assertEqual(man["duplicate_labels"], {"sfx_beaver": 2})
        self.assertEqual(man["duplicate_wavs"], {})
        self.assertEqual(man["empty_bank"], ["sfx_extra"])

        tab = report["tables"]
        self.assertEqual(tab["tables_scanned"], 1)
        self.assertEqual(tab["unique"], 3)
        self.assertEqual(tab["resolved_exact"], 1)
        self.assertEqual(tab["resolved_ci"], [{"ref": "m_Title", "label": "m_title"}])
        self.assertEqual(tab["missing"], [
            {"ref": "sfx_wolf", "tables": ["21_001.bin"], "count": 2}])
        self.assertIn("sfx_unused", report["unreferenced"])
        self.assertNotIn("m_title", report["unreferenced"])  # resolved by case
        self.assertNotIn("sfx_beaver", report["unreferenced"])
        self.assertEqual(report["families_by_bank"]["MUSIC"]["referenced"], 1)
        self.assertEqual(report["families_by_bank"]["UI"]["unreferenced"], 2)
        self.assertEqual(report["families_by_bank"]["unknown"]["missing_refs"], 1)

    def test_soundpack_mismatches_and_events(self):
        self.write_bank([
            ("sfx_beaver", "sfx_beaver.wav", "no", "Master", "ANIMAL", "sfx_3D"),
            ("m_title", "m_title.wav", "yes", "Master", "MUSIC", "m_env"),
            ("sfx_manifest_only", "sfx_manifest_only.wav", "no", "Master", "UI", "sfx_ui"),
        ], ["sfx_beaver.wav", "m_title.wav", "sfx_manifest_only.wav"])
        report = ac.analyze(self.cache)
        sp = report["soundpack"]
        self.assertTrue(sp["present"])
        self.assertEqual(sp["sounds"], 6)
        self.assertEqual(sp["duplicate_filenames"], {"m_lose.mpc": 2})
        self.assertEqual(sp["whitespace"],
                         [{"label": "sfx_space ", "filename": "sfx_space .mpc"}])
        self.assertEqual(sp["non_mpc"],
                         [{"label": "m_water", "filename": "m_minigame_water.vxn"}])
        self.assertEqual(sp["missing_from_manifest"],
                         ["m_lose", "m_water", "sfx_dup", "sfx_space "])
        self.assertEqual(sp["not_in_xml"], ["sfx_manifest_only"])
        self.assertEqual(sp["events"], 1)
        self.assertEqual(sp["missing_event_refs"],
                         [{"event": "evt", "sound": "sfx_absent"}])

    def test_shop_purchase_sounds_are_reported_as_coverage_gaps(self):
        targets = ["sfx_shop_object_buy", "sfx_shop_object_locked"]
        self.write_bank([
            ("sfx_ui_confirm", "sfx_ui_confirm.wav", "no", "Master", "UI", "sfx_ui"),
        ], ["sfx_ui_confirm.wav"])
        soundpack = self.root / "shop.xml"
        soundpack.write_text(
            '<soundpack><sounds>'
            '<sound label="sfx_shop_object_buy" filename="sfx_shop_object_buy.mpc"/>'
            '<sound label="sfx_shop_object_locked" filename="sfx_shop_object_locked.mpc"/>'
            '</sounds></soundpack>',
            encoding="utf-8",
        )

        report = ac.analyze(self.cache, soundpack_path=soundpack)

        self.assertEqual(report["soundpack"]["missing_from_manifest"], targets)
        self.assertEqual(report["soundpack"]["wav_candidates"],
                         {label: [] for label in targets})

    def test_missing_soundpack_and_tables_are_tolerated(self):
        self.write_bank([("sfx_beaver", "sfx_beaver.wav", "no", "Master", "ANIMAL", "x")],
                        ["sfx_beaver.wav"])
        for p in self.amz.glob("20.split_*"):
            p.unlink()
        report = ac.analyze(self.cache)
        self.assertFalse(report["soundpack"]["present"])
        self.assertEqual(report["tables"]["tables_scanned"], 0)
        self.assertEqual(report["tables"]["unique"], 0)
        self.assertIn("XML absent", ac.format_report(report))

    def test_cli_is_deterministic_and_read_only(self):
        self.write_bank([
            ("sfx_beaver", "sfx_beaver.wav", "no", "Master", "ANIMAL", "sfx_3D"),
        ], ["sfx_beaver.wav"])
        (self.tables / "21_001.bin").write_bytes(b"\x00sfx_missing\x00")
        before = sorted((p.relative_to(self.cache), p.stat().st_mtime_ns)
                        for p in self.cache.rglob("*") if p.is_file())
        out_json = self.root / "report.json"
        cmd = [sys.executable, str(TOOLS / "audio_coverage.py"), str(self.cache),
               "--json", str(out_json)]
        first = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               text=True)
        self.assertEqual(first.returncode, 0, first.stderr)
        second = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                text=True)
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertEqual(first.stdout, second.stdout)
        after = sorted((p.relative_to(self.cache), p.stat().st_mtime_ns)
                       for p in self.cache.rglob("*") if p.is_file())
        self.assertEqual(before, after)
        data = json.loads(out_json.read_text())
        self.assertEqual(data["tables"]["missing"][0]["ref"], "sfx_missing")
        self.assertIn("sfx_missing", first.stdout)
        strict = subprocess.run(cmd + ["--strict"], stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL)
        self.assertEqual(strict.returncode, 1)

    def test_explicit_soundpack_and_errors(self):
        self.write_bank([], [])
        xml = self.root / "pack.xml"
        xml.write_text('<soundpack><sounds><sound label="sfx_a" filename="sfx_a.mpc"'
                       ' bank="UI"/></sounds></soundpack>', encoding="utf-8")
        report = ac.analyze(self.cache, soundpack_path=xml)
        self.assertEqual(report["soundpack"]["sounds"], 1)
        self.assertEqual(report["soundpack"]["missing_from_manifest"], ["sfx_a"])
        empty = self.root / "empty"
        empty.mkdir()
        proc = subprocess.run(
            [sys.executable, str(TOOLS / "audio_coverage.py"), str(empty)],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.assertEqual(proc.returncode, 2)
        self.assertIn("missing manifest", proc.stderr)
        bad = self.audio / "manifest.tsv"
        bad.write_text("onlytwo\tcolumns\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            ac.parse_manifest(bad)


if __name__ == "__main__":
    unittest.main()
