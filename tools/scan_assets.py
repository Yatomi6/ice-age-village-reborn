#!/usr/bin/env python3
"""Scan extracted Ice Age Village asset chunks and classify their containers.

Usage:
    python3 tools/scan_assets.py <assets_dir> [--out research/asset-inventory.json]

Detects:
- AuroraX packs (LZMA resource archives)
- ZIP archives embedded (sound packs)
- XML payloads (e.g. sound pack descriptors)
- Nested zip entries from the game's data archive
"""
from __future__ import annotations

import json
import re
import struct
import sys
import zipfile
from pathlib import Path


def scan_zip_entries(data: bytes) -> list[str]:
    entries: list[str] = []
    pos = 0
    while True:
        i = data.find(b"PK\x03\x04", pos)
        if i < 0:
            break
        try:
            namelen = struct.unpack_from("<H", data, i + 26)[0]
            name = data[i + 30 : i + 30 + namelen].decode("utf-8", "ignore")
            if 0 < namelen < 200 and all(31 < ord(c) < 127 for c in name):
                entries.append(name)
        except struct.error:
            pass
        pos = i + 4
    return entries


def classify(path: Path) -> dict:
    data = path.read_bytes()
    info: dict = {"file": path.name, "size": len(data)}
    if len(data) >= 10:
        count, version = struct.unpack_from("<HI", data, 0)
        if 0 < count <= 100000 and 6 + 4 * (count + 1) <= len(data):
            offsets = struct.unpack_from(f"<{count + 1}I", data, 6)
            if offsets[0] >= 6 + 4 * (count + 1) and offsets[-1] <= len(data) and all(
                offsets[i] <= offsets[i + 1] for i in range(count)
            ):
                info["type"] = "aurorax"
                info["entries"] = count
                info["version"] = version
                return info
    if data[:4] == b"PK\x03\x04":
        info["type"] = "zip"
        try:
            info["zip_entries"] = zipfile.ZipFile(path).namelist()[:50]
        except zipfile.BadZipFile:
            info["zip_entries"] = scan_zip_entries(data)[:50]
        return info
    if b"<?xml" in data[:4096]:
        info["type"] = "xml"
        return info
    entries = scan_zip_entries(data)
    if entries:
        info["type"] = "zip-container"
        info["entry_count"] = len(entries)
        info["sample_entries"] = entries[:10]
        return info
    info["type"] = "raw"
    info["magic"] = data[:8].hex()
    return info


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print(__doc__)
        return 1
    src = Path(args[0])
    out_path = Path("research/asset-inventory.json")
    for i, a in enumerate(sys.argv):
        if a == "--out" and i + 1 < len(sys.argv):
            out_path = Path(sys.argv[i + 1])
    items = [classify(p) for p in sorted(src.iterdir()) if p.is_file()]
    summary: dict = {"dir": str(src), "file_count": len(items), "types": {}}
    for it in items:
        summary["types"][it["type"]] = summary["types"].get(it["type"], 0) + 1
    summary["files"] = items
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n")
    print(f"inventaire des assets: {out_path}")
    print(f"  {len(items)} fichiers: {summary['types']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
