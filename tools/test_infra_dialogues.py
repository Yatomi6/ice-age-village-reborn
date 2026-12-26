"""Synthetic tests for quest localization coverage; no game data is required."""
import json
import struct
import tempfile
import unittest
from pathlib import Path

import quest_dialogues as qd


def put_string(out, value):
    raw = value.encode("utf-8")
    out.extend(struct.pack("<H", len(raw)))
    out.extend(raw)


def quest_table(task_names=("Demo_Task1",)):
    out = bytearray(struct.pack("<I", 1))
    put_string(out, "Demo")
    out.extend(struct.pack("<IIH", 0, 0, 0))  # opaque values and prereq count
    out.extend(struct.pack("<H", len(task_names)))
    for name in task_names:
        put_string(out, name)
    out.extend(struct.pack("<III", 0, 0, 0))
    put_string(out, "")
    put_string(out, "Quest_Intro_Demo")
    out.extend(struct.pack("<I", 0))
    for key in ("Quest_Title_Demo", "Quest_Hint_Demo", "Quest_End_Demo"):
        put_string(out, key)
    out.extend(struct.pack("<I", 1))
    put_string(out, "")
    out.extend(struct.pack("<IIII", 0, 0, 0, 0))  # fixed trailing flags
    out.extend(struct.pack("<H", 0))  # no extra u16 values
    out.extend(struct.pack("<II", 0, 0))
    return bytes(out)


def task_table():
    out = bytearray(struct.pack("<I", 1))
    put_string(out, "Demo_Task1")
    out.extend(struct.pack("<IHHHI", 0, 2, 0, 0, 0))
    put_string(out, "Quest_Task_Demo_Task1")
    out.extend(struct.pack("<HI", 0, 0))
    put_string(out, "")
    put_string(out, "")
    out.extend(struct.pack("<I", 0))
    return bytes(out)


def lang_file(entries):
    out = bytearray()
    for key, text in entries.items():
        key_bytes = key.encode("utf-8")
        text_bytes = text.encode("utf-8")
        out.extend(struct.pack(">H", len(key_bytes)))
        out.extend(key_bytes)
        out.extend(struct.pack(">H", len(text_bytes)))
        out.extend(text_bytes)
        out.extend(struct.pack(">I", 1))
    out.extend(qd.LANG_TERMINATOR)
    return bytes(out)


class QuestDialoguesTests(unittest.TestCase):
    def test_parse_lang_and_template_signature(self):
        parsed, duplicates, invalid_texts = qd.parse_lang(
            lang_file({"k": "Value {0} %s"}), "synthetic.bin"
        )
        self.assertEqual(parsed, {"k": "Value {0} %s"})
        self.assertEqual(duplicates, 0)
        self.assertEqual(invalid_texts, 0)
        self.assertEqual(
            qd.template_signature(parsed["k"]),
            (("brace:0", 1), ("printf:%s", 1)),
        )

    def test_references_coverage_and_template_mismatch(self):
        required = {
            "Quest_Intro_Demo",
            "Quest_Title_Demo",
            "Quest_Hint_Demo",
            "Quest_End_Demo",
            "Quest_Task_Demo_Task1",
        }
        english = {key: "Text {0}" for key in required}
        french = dict(english)
        french["Quest_Intro_Demo"] = "Texte"
        french.pop("Quest_Hint_Demo")
        with tempfile.TemporaryDirectory() as temp:
            cache = Path(temp)
            (cache / "tables").mkdir()
            (cache / "lang").mkdir()
            (cache / "tables" / "21_003.bin").write_bytes(quest_table())
            (cache / "tables" / "21_004.bin").write_bytes(task_table())
            (cache / "lang" / "22.pak_000.bin").write_bytes(lang_file(english))
            (cache / "lang" / "22.pak_001.bin").write_bytes(lang_file(french))

            report = qd.analyze(cache)

        self.assertEqual(report["definitions"]["quests"], 1)
        self.assertEqual(report["definitions"]["resolved_task_links"], 1)
        self.assertEqual(report["consistency"]["missing_task_links"], 0)
        self.assertEqual(
            report["definitions"]["distinct_referenced_localization_keys"], 5
        )
        en, fr = report["languages"]
        self.assertEqual(en["missing_keys"], 0)
        self.assertEqual(fr["missing_keys"], 1)
        self.assertEqual(fr["template_mismatches"], 1)
        self.assertEqual(fr["same_as_english"], 3)
        self.assertFalse(report["language_count_matches_expected"])
        self.assertTrue(report["english_baseline_present"])
        self.assertNotIn("Quest_Intro_Demo", repr(report))
        self.assertNotIn("Text {0}", repr(report))

    def test_reports_unresolved_task_links(self):
        with tempfile.TemporaryDirectory() as temp:
            cache = Path(temp)
            (cache / "tables").mkdir()
            (cache / "lang").mkdir()
            (cache / "tables" / "21_003.bin").write_bytes(
                quest_table(("NotInTaskTable",))
            )
            (cache / "tables" / "21_004.bin").write_bytes(task_table())
            (cache / "lang" / "22.pak_000.bin").write_bytes(lang_file({}))
            report = qd.analyze(cache)
        self.assertEqual(report["consistency"]["missing_task_links"], 1)
        with self.assertRaises(qd.FormatError):
            qd.parse_tasks(task_table()[:-1])

    def test_export_writes_only_to_new_external_directory(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            cache = root / "cache"
            (cache / "tables").mkdir(parents=True)
            (cache / "lang").mkdir()
            (cache / "tables" / "21_003.bin").write_bytes(quest_table())
            (cache / "tables" / "21_004.bin").write_bytes(task_table())
            translation = {
                "Quest_Intro_Demo": "Synthetic dialogue",
                "Quest_Title_Demo": "Synthetic title",
                "Quest_Hint_Demo": "Synthetic hint",
                "Quest_End_Demo": "Synthetic ending",
                "Quest_Task_Demo_Task1": "Synthetic task",
            }
            (cache / "lang" / "22.pak_000.bin").write_bytes(
                lang_file(translation)
            )
            output = root / "local-export"
            qd.export_dialogues(cache, output)
            document = json.loads(
                (output / "22.pak_000.json").read_text(encoding="utf-8")
            )
            self.assertEqual(document["entries"], translation)
            with self.assertRaisesRegex(ValueError, "already exists"):
                qd.export_dialogues(cache, output)
            repository_target = (
                Path(qd.__file__).resolve().parents[1] / ".dialogues-test-output"
            )
            with self.assertRaisesRegex(ValueError, "outside the repository"):
                qd.export_dialogues(cache, repository_target)

    def test_rejects_truncated_lang_entry(self):
        with self.assertRaisesRegex(qd.FormatError, "truncated"):
            qd.parse_lang(b"\x00\x02x", "broken.bin")

    def test_counts_invalid_text_encoding_without_losing_entry(self):
        raw = bytearray(struct.pack(">H", 1) + b"k")
        raw.extend(struct.pack(">H", 1) + b"\xff" + struct.pack(">I", 0))
        raw.extend(qd.LANG_TERMINATOR)
        entries, duplicates, invalid_texts = qd.parse_lang(bytes(raw), "bad.bin")
        self.assertEqual(entries, {"k": "\ufffd"})
        self.assertEqual(duplicates, 0)
        self.assertEqual(invalid_texts, 1)


if __name__ == "__main__":
    unittest.main()
