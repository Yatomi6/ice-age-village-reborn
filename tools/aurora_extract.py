#!/usr/bin/env python3
"""Extract Gameloft AuroraX pack chunks (LZMA-compressed resource blobs).

Format (matches aluigi's `uno_friends_aurora.bms`):
    u16 file_count
    u32 version
    u32 offsets[file_count + 1]   # last entry points at end of archive
    for each file:
        u8  flags (0x7f observed on Ice Age Village)
        ... LZMA "alone" stream (props + dict size + uncompressed size)

Usage:
    python3 tools/aurora_extract.py <assets_dir> <output_dir> [--limit N]

The extracted data is proprietary: keep it outside the repository.
"""
from __future__ import annotations

import lzma
import os
import struct
import sys
from pathlib import Path


def parse_header(data: bytes) -> tuple[int, int, list[int]] | None:
    if len(data) < 10:
        return None
    count, version = struct.unpack_from("<HI", data, 0)
    if count == 0 or count > 100000:
        return None
    if 6 + 4 * (count + 1) > len(data):
        return None
    offsets = struct.unpack_from(f"<{count + 1}I", data, 6)
    if offsets[0] < 6 + 4 * (count + 1) or offsets[-1] > len(data):
        return None
    if any(offsets[i] > offsets[i + 1] for i in range(count)):
        return None
    return count, version, list(offsets)


def extract_chunk(path: Path, out_dir: Path) -> dict:
    data = path.read_bytes()
    header = parse_header(data)
    if header is None:
        return {"file": path.name, "status": "not-aurorax"}
    count, version, offsets = header
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {"file": path.name, "status": "ok", "version": version, "entries": []}
    for i in range(count):
        start, end = offsets[i], offsets[i + 1]
        blob = data[start + 1 : end]
        flags = data[start]
        target = out_dir / f"{path.name}_{i:03d}.bin"
        try:
            decoded = lzma.decompress(blob, format=lzma.FORMAT_ALONE)
            target.write_bytes(decoded)
            meta["entries"].append(
                {"index": i, "flags": flags, "compressed": end - start - 1, "size": len(decoded), "out": target.name}
            )
        except lzma.LZMAError as err:
            target.write_bytes(blob)
            meta["entries"].append(
                {"index": i, "flags": flags, "compressed": end - start - 1, "size": len(blob), "out": target.name, "error": str(err)}
            )
    return meta


def group_splits(files: list[Path]) -> list[tuple[str, list[Path]]]:
    """Group split chunks such as 20000..20003 (base 20) or 50000..50001 (base 500)."""
    groups: dict[str, list[Path]] = {}
    for f in files:
        name = f.name
        if len(name) >= 4 and name[-3:].isdigit():
            base = name[:-3]
            groups.setdefault(base, []).append(f)
        else:
            groups.setdefault(name, []).append(f)
    out = []
    for base, parts in sorted(groups.items()):
        parts.sort(key=lambda p: p.name)
        out.append((base, parts))
    return out


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    limit = None
    for a in sys.argv[1:]:
        if a.startswith("--limit="):
            limit = int(a.split("=", 1)[1])
    if len(args) < 2:
        print(__doc__)
        return 1
    src, dst = Path(args[0]), Path(args[1])
    files = sorted(f for f in src.iterdir() if f.is_file() and f.name.split(".")[0].isdigit())
    groups = group_splits(files)
    if limit:
        groups = groups[:limit]
    ok = skipped = 0
    tmp = dst / ".reassembled"
    tmp.mkdir(parents=True, exist_ok=True)
    for base, parts in groups:
        if len(parts) > 1:
            joined = tmp / f"{base}.pak"
            with joined.open("wb") as out:
                for part in parts:
                    out.write(part.read_bytes())
            target = joined
        else:
            target = parts[0]
        result = extract_chunk(target, dst)
        if result["status"] == "ok":
            ok += 1
        else:
            skipped += 1
            # Non-AuroraX assets (raw manifest `999`, empty `0`, …) are kept as-is
            # so the extraction covers every file.
            (dst / f"raw_{target.stem}.bin").write_bytes(target.read_bytes())
        if len(parts) > 1:
            target.unlink(missing_ok=True)
    try:
        tmp.rmdir()
    except OSError:
        pass
    print(f"archives AuroraX extraites: {ok}, ignorées: {skipped}, sortie: {dst}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
