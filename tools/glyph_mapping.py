#!/usr/bin/env python3
"""Export bitmap-font glyph frame -> Unicode codepoint mapping.

Reads the local cache (``lang/*.bin`` and ``index.json``) and writes a JSON
mapping table. No game asset is copied into the repository; the table only
contains frame indices and Unicode codepoints.

The atlases of archives 3/5/7/9/11/13 are generated from the sorted unique
characters of the matching ``.LANG`` file, with a few characters skipped
(markup/control/older translations) and a few extra glyph frames not present
in the current ``.LANG``. Alignment corrections live in
``tools/glyph_corrections.json`` (provenance and confidence are documented in
``research/25-glyph-mapping.md``). ``1_000`` is the Latin/Cyrillic atlas:
ASCII frames follow ``frame = codepoint - 30`` and frames 204..269 follow the
Russian alphabet order.

Usage:
    python3 tools/glyph_mapping.py --cache ~/iav-cache \
        --out /tmp/glyph-map.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import struct
from pathlib import Path

ATLASES = ["1_000", "3_000", "5.pak_000", "7.pak_000", "9.pak_000", "11_000", "13_000"]
CYRILLIC = "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя"
# First frame -> successive visible characters. Repeated shapes are intentional.
# Composite kerning pairs have no single codepoint (research/25-glyph-mapping.md).
LATIN_RUNS = {
    98: "ěÀÁàáÂâÃãÄäÅÆÇç",
    113: "ÈÉèéÊêËëÌÍìíÎîÏïıĐÑñ",
    133: "ÒÓòóÔôÕõÖöøÙûÚùúÛÜüÝýß",
    155: "ĄąĘęŚśĆćŹŻŁłŃń¡İĞğŞş",
    177: "ÇČčĎďĚěŇňŘřŠšŤťŽžŮů",
    198: "ǲźż",
    204: CYRILLIC,
    270: "Ее$¥£",
    277: "€¿;@\"*#©™…",
    309: "¥₤®",
}
LATIN_PROVENANCE_CODEPOINTS = (0xE9, 0xE8, 0xE0, 0xE7, 0xF4, 0xEE, 0xF9, 0x27)


def parse_lang(data: bytes) -> list[str]:
    """Parse big-endian Gameloft .LANG entries and return text strings."""
    out: list[str] = []
    pos = 0
    while pos + 4 <= len(data):
        id_len = struct.unpack_from(">H", data, pos)[0]
        if id_len == 0 and data[pos + 2:pos + 4] == b"\x00\x1c":
            break
        if id_len == 0 or id_len > 4096 or pos + 2 + id_len + 2 > len(data):
            break
        pos += 2 + id_len
        text_len = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        if pos + text_len + 4 > len(data):
            break
        out.append(data[pos:pos + text_len].decode("utf-8", "replace"))
        pos += text_len + 4
    return out


def frame_counts(cache: Path) -> dict[str, int]:
    index = json.loads((cache / "index.json").read_text())
    counts = {}
    for item in index.get("textures", []):
        src = item.get("source", "")
        if src.endswith(".bin"):
            name = src[:-4]
        else:
            name = src
        if name in ATLASES and "frames" in item:
            counts[name] = int(item["frames"])
    return counts


def build_lang_chars(cache: Path, lang_file: str, filt: str) -> list[str]:
    text = "".join(parse_lang((cache / "lang" / lang_file).read_bytes()))
    chars = sorted(set(text))
    if filt == "noncjk":
        chars = [c for c in chars if not (0x3400 <= ord(c) <= 0x9FFF)]
    return chars


def map_sorted_atlas(frames: int, chars: list[str], skips: set[int], extras: set[int],
                     additions: list[int] | None = None) -> list[int | None]:
    """Map frames 2..N-1 to the sorted character list in order.

    Frames 0/1 (newline/space or reserved) stay unresolved. Characters whose
    index is in ``skips`` are not present in the atlas; frames in ``extras``
    are extra glyphs not found in the current ``.LANG`` file.
    """
    mapping: list[int | None] = [None] * frames
    # Skips refer to the original .LANG indices. Preserve duplicate glyphs
    # (notably the Arabic presentation forms) when merging the additions.
    codes = sorted([ord(ch) for i, ch in enumerate(chars) if i not in skips] + (additions or []))
    ci = 2 if len(chars) > 2 else 0
    for fi in range(2, frames):
        if fi in extras:
            continue
        if ci >= len(codes):
            break
        mapping[fi] = codes[ci]
        ci += 1
    return mapping


def map_latin_atlas(frames: int) -> list[int | None]:
    mapping: list[int | None] = [None] * frames
    for fi in range(2, min(97, frames)):
        mapping[fi] = fi + 30  # 2 -> space (32), 96 -> '~' (126)
    for start, run in LATIN_RUNS.items():
        for fi, char in enumerate(run, start):
            if fi < frames:
                mapping[fi] = ord(char)
    return mapping


def latin_glyph_provenance(mapping: list[int | None]) -> list[dict]:
    """Record source frames for the French accents and straight apostrophe."""
    entries = []
    for codepoint in LATIN_PROVENANCE_CODEPOINTS:
        try:
            frame = mapping.index(codepoint)
        except ValueError:
            continue
        entries.append({
            "codepoint": codepoint,
            "blob": "1_000.bin",
            "frame": frame,
            "confidence": "high",
        })
    return entries


def export(cache: Path, corrections: dict) -> dict:
    counts = frame_counts(cache)
    atlases = {}
    for name in ATLASES:
        if name in counts:
            frames = counts[name]
        elif name in corrections:
            frames = int(corrections[name]["frames"])
        else:
            continue
        if name == "1_000":
            mapping = map_latin_atlas(frames)
            info = {
                "source": "latin_cyrillic",
                "source_blob": "1_000.bin",
                "lang": None,
                "frames": frames,
                "mapped": sum(v is not None for v in mapping),
                "glyph_provenance": latin_glyph_provenance(mapping),
            }
        else:
            corr = corrections[name]
            lang_file = corr["lang"]
            filt = corr.get("filter", "all")
            chars = build_lang_chars(cache, lang_file, filt)
            skips = set(int(i) for i in corr["skips"])
            extras = set(int(i) for i in corr["extra_frames"])
            additions = list(corr.get("add_codepoints", []))
            for first, last in corr.get("add_ranges", []):
                additions.extend(range(first, last + 1))
            if "chars_sha256" in corr:
                digest = hashlib.sha256("".join(chars).encode()).hexdigest()
                expected = len(chars) - len(skips) + len(additions) + len(extras)
                if digest != corr["chars_sha256"] or frames != corr["frames"] or frames != expected:
                    raise ValueError(f"{name}: incompatible atlas or .LANG character set")
            mapping = map_sorted_atlas(frames, chars, skips, extras, additions)
            info = {
                "source": "sorted_lang_chars",
                "lang": lang_file,
                "filter": filt,
                "frames": frames,
                "chars": len(chars),
                "mapped": sum(v is not None for v in mapping),
            }
        unresolved = [i for i, v in enumerate(mapping) if v is None]
        info["unresolved"] = len(unresolved)
        info["unresolved_frames"] = unresolved
        info["mapping"] = mapping
        atlases[name] = info
    return {"schema": 1, "atlases": atlases}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--cache", type=Path, default=Path.home() / "iav-cache")
    ap.add_argument("--out", type=Path, default=None)
    ap.add_argument("--corrections", type=Path, default=Path(__file__).with_name("glyph_corrections.json"))
    args = ap.parse_args()
    corrections = json.loads(args.corrections.read_text())
    doc = export(args.cache.expanduser(), corrections)
    out = args.out or (args.cache.expanduser() / "fonts" / "glyph-map.json")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n")
    summary = {k: {"frames": v["frames"], "mapped": v["mapped"], "unresolved": v["unresolved"]}
               for k, v in doc["atlases"].items()}
    print(json.dumps(summary, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
