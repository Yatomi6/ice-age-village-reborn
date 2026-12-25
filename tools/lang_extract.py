#!/usr/bin/env python3
"""Parse Ice Age Village localization files (Gameloft .LANG format).

Format (big-endian):
    repeated records:
        u16 id_len | id bytes | u16 text_len | text (utf-8) | u32 section
    terminated by 00 00 00 1c

Samples come from extracted AuroraX blobs named `22.pak_XXX.bin`
(one language per blob). Usage:
    python3 tools/lang_extract.py <extracted_dir> <out_dir> [--catalog research/localization-catalog.json]

Writes full localizations to <out_dir> (outside the repo) and only a
catalog summary (ids + short names, no long texts) to --catalog.
"""
from __future__ import annotations

import json
import struct
import sys
from collections import Counter, defaultdict
from pathlib import Path

TERMINATOR = b"\x00\x00\x00\x1c"


def parse_lang(data: bytes) -> list[tuple[str, str, int]]:
    pos = 0
    n = len(data)
    out: list[tuple[str, str, int]] = []
    while pos + 8 <= n:
        id_len = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        if id_len == 0 or pos + id_len + 2 > n:
            break
        key = data[pos : pos + id_len].decode("latin1", "ignore")
        pos += id_len
        text_len = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        text = data[pos : pos + text_len].decode("utf-8", "ignore")
        pos += text_len
        if pos + 4 > n:
            break
        section = struct.unpack_from(">I", data, pos)[0]
        pos += 4
        out.append((key, text, section))
        if data[pos : pos + 4] == TERMINATOR:
            break
    return out


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    catalog_path = Path("research/localization-catalog.json")
    for i, a in enumerate(sys.argv):
        if a == "--catalog" and i + 1 < len(sys.argv):
            catalog_path = Path(sys.argv[i + 1])
    if len(args) < 2:
        print(__doc__)
        return 1
    src, out_dir = Path(args[0]), Path(args[1])
    out_dir.mkdir(parents=True, exist_ok=True)

    languages = []
    english: list[tuple[str, str, int]] = []
    for f in sorted(src.glob("22.pak_*.bin")):
        entries = parse_lang(f.read_bytes())
        if not entries:
            continue
        probe = entries[0][1]
        name = f.stem
        (out_dir / f"{name}.json").write_text(
            json.dumps({k: t for k, t, _ in entries}, ensure_ascii=False, indent=0)
        )
        languages.append({"file": f.name, "entries": len(entries), "sample": probe})
        if probe.startswith("Decorations"):
            english = entries

    if not english:
        english = parse_lang((src / "22.pak_000.bin").read_bytes())

    elements: dict[str, dict[str, str]] = defaultdict(dict)
    for key, text, _ in english:
        if not key.startswith("ElementName_"):
            continue
        parts = key.split("_", 2)
        if len(parts) < 3:
            continue
        cat = parts[1].lower()
        raw_id = parts[2]
        elements[cat][raw_id] = text

    quests: dict[str, dict[str, str]] = defaultdict(dict)
    for key, text, _ in english:
        if not key.startswith("Quest"):
            continue
        parts = key.split("_")
        # Quest_Title_<id>, Quest_Intro_<id>, Quest_End_<id>, Quest_Task_<id>_TaskN
        if len(parts) >= 3 and parts[1] in {"Title", "Intro", "End", "Hint"}:
            qid = "_".join(parts[2:])
            quests[qid][parts[1].lower()] = text
        elif len(parts) >= 4 and parts[1] == "Task":
            qid = "_".join(parts[2:-1])
            quests[qid]["tasks"] = (quests[qid].get("tasks", "") + "\n" + text).strip()
            quests[qid]["title"] = quests[qid].get("title", qid)

    catalog = {
        "languages": languages,
        "element_counts": {cat: len(v) for cat, v in elements.items()},
        "elements": {cat: v for cat, v in elements.items() if cat in {"ani", "hab", "spe", "fun"}},
        "quest_count": len(quests),
        "quests": {
            qid: {
                "title": q.get("title", ""),
                "tasks": q.get("tasks", ""),
                "has_intro": "intro" in q,
            }
            for qid, q in sorted(quests.items())
        },
    }
    catalog_path.parent.mkdir(parents=True, exist_ok=True)
    catalog_path.write_text(json.dumps(catalog, ensure_ascii=False, indent=1) + "\n")
    print(f"langues extraites: {len(languages)} -> {out_dir}")
    print(f"catalogue: {catalog_path} ({sum(catalog['element_counts'].values())} éléments, {len(quests)} quêtes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
