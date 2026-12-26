"""Tests for tools/glyph_mapping.py (stdlib only, synthetic cache)."""
import json
import struct
import tempfile
import unittest
from pathlib import Path

import glyph_mapping as gm


def lang_bytes(entries):
    out = bytearray()
    for text in entries:
        ident = b"k"
        out += struct.pack(">H", len(ident)) + ident
        raw = text.encode("utf-8")
        out += struct.pack(">H", len(raw)) + raw + struct.pack(">I", 1)
    out += b"\x00\x00\x00\x1c"
    return bytes(out)


class GlyphMappingTest(unittest.TestCase):
    def test_parse_lang(self):
        data = lang_bytes(["abc", "dé"])
        self.assertEqual(gm.parse_lang(data), ["abc", "dé"])

    def test_sorted_mapping_with_skips_and_extras(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "lang").mkdir()
            (root / "lang" / "22.pak_000.bin").write_bytes(lang_bytes(["\n abcde"]))
            (root / "index.json").write_text(json.dumps({"textures": [
                {"source": "1_000.bin", "frames": 300},
                {"source": "13_000.bin", "frames": 8},
            ]}))
            corr = {
                "13_000": {"lang": "22.pak_000.bin", "filter": "all", "frames": 8,
                            "skips": [3], "extra_frames": [4]},
            }
            doc = gm.export(root, corr)
            # frames 0/1 unresolved, frame 2 -> 'a', skip 'b', frame 3 -> 'c',
            # frame 4 extra -> unresolved, frames 5 -> 'd', 6 -> 'e'
            mapping = doc["atlases"]["13_000"]["mapping"]
            self.assertEqual(mapping, [None, None, ord("a"), ord("c"), None, ord("d"), ord("e"), None])
            # 1_000 ASCII base
            m1000 = doc["atlases"]["1_000"]["mapping"]
            self.assertEqual(m1000[2], ord(" "))
            self.assertEqual(m1000[35], ord("A"))

    def test_cyrillic_block(self):
        mapping = gm.map_latin_atlas(312)
        self.assertEqual(mapping[204], ord("А"))
        self.assertEqual(mapping[269], ord("я"))
        self.assertEqual(mapping[35], ord("A"))

    def test_corrections_file_shape(self):
        corr = json.loads((Path(__file__).with_name("glyph_corrections.json")).read_text())
        for name in ["13_000", "3_000", "5.pak_000", "7.pak_000", "9.pak_000", "11_000"]:
            self.assertIn(name, corr)
            self.assertGreater(corr[name]["frames"], 0)
            self.assertIsInstance(corr[name]["skips"], list)
            self.assertIsInstance(corr[name]["extra_frames"], list)


if __name__ == "__main__":
    unittest.main()
