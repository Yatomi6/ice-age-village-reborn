"""Tests synthétiques de tools/ui_reborn_labels.py (aucun cache réel requis)."""
from __future__ import annotations

import contextlib
import io
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import ui_reborn_labels as ul  # noqa: E402

EXPECTED_SCREENS = [
    "hud_village",
    "boutique",
    "inventaire",
    "collections",
    "nurserie",
    "carte_social",
    "mini_jeux",
    "pause_options",
    "vip_iap",
    "statut_dialogue",
    "titre_chargement",
    "navigation",
]


def lang_blob(entries: list[tuple[str, str]], terminate: bool = True) -> bytes:
    """Construit un blob `.LANG` synthétique au format Gameloft (big-endian)."""
    out = bytearray()
    for key, text in entries:
        key_bytes = key.encode("latin1")
        text_bytes = text.encode("utf-8")
        out.extend(struct.pack(">H", len(key_bytes)))
        out.extend(key_bytes)
        out.extend(struct.pack(">H", len(text_bytes)))
        out.extend(text_bytes)
        out.extend(struct.pack(">I", 1))
    if terminate:
        out.extend(ul.TERMINATOR)
    return bytes(out)


def synthetic_screen() -> dict:
    return {
        "id": "demo",
        "title": "Écran de démonstration",
        "captures": "#0",
        "notes": "Écran synthétique utilisé par les tests.",
        "keys": [
            "Demo_Ok",
            "Demo_EmptyFr",
            "Demo_EmptyEn",
            "Demo_EmptyBoth",
            "Demo_MissingFr",
            "Demo_MissingEn",
            "Demo_MissingBoth",
        ],
        "families": ["Demo_"],
    }


EN_ENTRIES = [
    ("Demo_Ok", "Pick | up"),
    ("Demo_EmptyFr", "Ready\nnow"),
    ("Demo_EmptyEn", "   "),
    ("Demo_EmptyBoth", ""),
    ("Demo_MissingFr", "English only"),
    ("Demo_Other", "Other"),
]
FR_ENTRIES = [
    ("Demo_Ok", "Prendre | ici"),
    ("Demo_EmptyFr", " "),
    ("Demo_EmptyEn", "Prêt"),
    ("Demo_EmptyBoth", ""),
    ("Demo_MissingEn", "Français seulement"),
    ("Demo_Other", "Autre"),
]


def build(
    screens: list[dict] | None = None,
    en_entries: list[tuple[str, str]] | None = None,
    fr_entries: list[tuple[str, str]] | None = None,
) -> dict:
    en = ul.LangFile(Path("22.pak_000.bin"), dict(en_entries or EN_ENTRIES))
    fr = ul.LangFile(Path("22.pak_001.bin"), dict(fr_entries or FR_ENTRIES))
    return ul.build_report(en, fr, [synthetic_screen()] if screens is None else screens)


class ParseLangTests(unittest.TestCase):
    def test_roundtrip_and_sections(self):
        entries, duplicates, suspect = ul.parse_lang(
            lang_blob([("Key_A", "Valeur A"), ("Key_B", "Value B")])
        )
        self.assertEqual(entries, {"Key_A": "Valeur A", "Key_B": "Value B"})
        self.assertEqual((duplicates, suspect), (0, 0))

    def test_duplicate_keeps_first_value(self):
        entries, duplicates, _ = ul.parse_lang(
            lang_blob([("Key_A", "first"), ("Key_A", "second")])
        )
        self.assertEqual(entries["Key_A"], "first")
        self.assertEqual(duplicates, 1)

    def test_truncated_blob_stops_cleanly(self):
        raw = lang_blob([("Key_A", "Valeur A"), ("Key_B", "Value B")], terminate=False)
        entries, _, _ = ul.parse_lang(raw[:-6])
        self.assertEqual(entries, {"Key_A": "Valeur A"})

    def test_invalid_utf8_counted_as_suspect(self):
        raw = bytearray()
        key = b"Key_Bad"
        text = b"caf\xff"
        raw.extend(struct.pack(">H", len(key)))
        raw.extend(key)
        raw.extend(struct.pack(">H", len(text)))
        raw.extend(text)
        raw.extend(struct.pack(">I", 1))
        raw.extend(ul.TERMINATOR)
        entries, _, suspect = ul.parse_lang(bytes(raw))
        self.assertEqual(suspect, 1)
        self.assertEqual(entries["Key_Bad"], "caf")

    def test_empty_payload(self):
        self.assertEqual(ul.parse_lang(b""), ({}, 0, 0))


class ReportTests(unittest.TestCase):
    def test_status_matrix(self):
        report = build()
        rows = {r["key"]: r for r in report["screens"][0]["rows"]}
        self.assertEqual(rows["Demo_Ok"]["status"], ul.STATUS_OK)
        self.assertEqual(rows["Demo_EmptyFr"]["status"], ul.STATUS_EMPTY_FR)
        self.assertEqual(rows["Demo_EmptyEn"]["status"], ul.STATUS_EMPTY_EN)
        self.assertEqual(rows["Demo_EmptyBoth"]["status"], ul.STATUS_EMPTY_BOTH)
        self.assertEqual(rows["Demo_MissingFr"]["status"], ul.STATUS_MISSING_FR)
        self.assertEqual(rows["Demo_MissingEn"]["status"], ul.STATUS_MISSING_EN)
        self.assertEqual(rows["Demo_MissingBoth"]["status"], ul.STATUS_MISSING_BOTH)

    def test_provenance_and_texts(self):
        rows = {r["key"]: r for r in build()["screens"][0]["rows"]}
        self.assertEqual(rows["Demo_Ok"]["en"], "Pick | up")
        self.assertEqual(rows["Demo_Ok"]["fr"], "Prendre | ici")
        self.assertEqual(rows["Demo_Ok"]["provenance"], "22.pak_000.bin + 22.pak_001.bin")
        self.assertEqual(rows["Demo_MissingFr"]["provenance"], ul.UNCONFIRMED)
        self.assertIsNone(rows["Demo_MissingFr"]["fr"])
        self.assertIsNone(rows["Demo_MissingBoth"]["en"])

    def test_missing_and_empty_lists(self):
        screen = build()["screens"][0]
        self.assertEqual(
            screen["missing"], ["Demo_MissingFr", "Demo_MissingEn", "Demo_MissingBoth"]
        )
        self.assertEqual(
            screen["empty"], ["Demo_EmptyFr", "Demo_EmptyEn", "Demo_EmptyBoth"]
        )

    def test_family_stats(self):
        family = build()["screens"][0]["families"][0]
        self.assertEqual(family["prefix"], "Demo_")
        self.assertEqual(family["keys_en"], 6)
        self.assertEqual(family["missing_fr"], 1)
        self.assertEqual(family["keys_fr"], 5)
        self.assertEqual(family["empty_fr"], 2)

    def test_summary_and_sources(self):
        report = build()
        self.assertEqual(report["summary"]["screens"], 1)
        self.assertEqual(report["summary"]["keys"], 7)
        self.assertEqual(report["summary"]["ok"], 1)
        self.assertEqual(report["summary"]["problems"], 6)
        self.assertEqual(report["sources"]["en"]["entries"], 6)
        self.assertEqual(report["sources"]["fr"]["entries"], 6)

    def test_problem_detection(self):
        self.assertTrue(ul.has_problems(build()))
        clean = build(
            en_entries=[("Demo_Ok", "EN")],
            fr_entries=[("Demo_Ok", "FR")],
        )
        self.assertTrue(ul.has_problems(clean))  # les autres clés manquent


class RenderTests(unittest.TestCase):
    def test_markdown_escapes_cells(self):
        report = build()
        markdown = ul.render_markdown(report)
        self.assertIn("## Écran de démonstration (`demo`)", markdown)
        self.assertIn("Pick \\| up", markdown)
        self.assertIn("Ready now", markdown)
        self.assertIn("(vide)", markdown)
        self.assertIn("Clés absentes :", markdown)
        self.assertIn("Textes vides :", markdown)
        self.assertIn("Famille `Demo_` : 6 clés EN", markdown)

    def test_markdown_keys_only_omits_texts(self):
        markdown = ul.render_markdown(build(), keys_only=True)
        self.assertIn("`Demo_Ok`", markdown)
        self.assertNotIn("Prendre", markdown)
        self.assertIn("| Clé | Statut | Provenance |", markdown)

    def test_json_roundtrip(self):
        report = build()
        payload = ul.render_json(report)
        self.assertEqual(json.loads(payload), report)
        self.assertTrue(payload.endswith("\n"))


class CatalogTests(unittest.TestCase):
    def test_screens_cover_expected_set(self):
        self.assertEqual([s["id"] for s in ul.SCREENS], EXPECTED_SCREENS)

    def test_screen_entries_are_well_formed(self):
        for screen in ul.SCREENS:
            self.assertTrue(screen["title"])
            self.assertTrue(screen["keys"], screen["id"])
            self.assertTrue(screen["families"], screen["id"])
            self.assertIn("captures", screen)
            for key in screen["keys"]:
                self.assertTrue(key and key.strip() == key, key)
                self.assertNotIn(" ", key)

    def test_no_duplicate_key_across_screens(self):
        seen: dict[str, str] = {}
        for screen in ul.SCREENS:
            for key in screen["keys"]:
                self.assertNotIn(key, seen, f"{key} déjà dans {seen.get(key)}")
                seen[key] = screen["id"]

    def test_code_used_keys_are_listed(self):
        # Clés relevées par l'audit R17/R18 dans crates/reborn-app/src/*.rs
        # et absentes de l'inventaire R13, rattachées ici par fonction Rust.
        seen = {key for screen in ul.SCREENS for key in screen["keys"]}
        expected = {
            "Achievement_Popup_Complete",
            "MainButtonPrevious",
            "MainContinue",
            "MainHelp_Button_Back",
            "MainHelp_Resources_Coins_Title",
            "MainHelp_Resources_Cash_Title",
            "MainHelp_Resources_Reputation_Title",
            "MainMiscLoading",
            "MainMiscTapToCont",
            "MainSounds",
            "MessageCollectionItemLocked",
            "MessageCollection_Title",
            "MessageCoppa_Confirm",
            "MessageOpenNest",
            "MessageQuestionMark",
            "Quest_Reward",
            "SNS_Game_Title",
        }
        self.assertEqual(expected - seen, set())


class MainTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        (self.dir / "22.pak_000.bin").write_bytes(lang_blob(EN_ENTRIES))
        (self.dir / "22.pak_001.bin").write_bytes(lang_blob(FR_ENTRIES))

    def tearDown(self):
        self.tmp.cleanup()

    def test_writes_markdown_and_json(self):
        md = self.dir / "out.md"
        js = self.dir / "out.json"
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            code = ul.main(
                [
                    "--lang-dir",
                    str(self.dir),
                    "--md",
                    str(md),
                    "--json",
                    str(js),
                    "--screen",
                    "hud_village",
                ]
            )
        self.assertEqual(code, 0)
        self.assertIn("HUD village", md.read_text(encoding="utf-8"))
        payload = json.loads(js.read_text(encoding="utf-8"))
        self.assertEqual(payload["summary"]["screens"], 1)
        self.assertEqual(payload["screens"][0]["id"], "hud_village")
        self.assertEqual(payload["lang_dir"], str(self.dir))

    def test_strict_flag_reports_missing_keys(self):
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            code = ul.main([str(self.dir), "--screen", "hud_village", "--strict"])
        self.assertEqual(code, 1)

    def test_positional_lang_dir_is_accepted(self):
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            code = ul.main([str(self.dir), "--screen", "inventaire"])
        self.assertEqual(code, 0)

    def test_missing_blob_dir_returns_two(self):
        empty = self.dir / "vide"
        empty.mkdir()
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(ul.main([str(empty), "--screen", "hud_village"]), 2)

    def test_unknown_screen_returns_two(self):
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(ul.main([str(self.dir), "--screen", "inconnu"]), 2)

    def test_list_screens(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(ul.main(["--list-screens"]), 0)

    def test_select_screens_preserves_order(self):
        picked = ul.select_screens(["vip_iap", "hud_village"])
        self.assertEqual([s["id"] for s in picked], ["hud_village", "vip_iap"])
        self.assertEqual(len(ul.select_screens(None)), len(ul.SCREENS))


if __name__ == "__main__":
    unittest.main()
