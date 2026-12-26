#!/usr/bin/env python3
"""Audit that every APK game asset is accounted for in the local caches.

Checks:
  * assets/ groups  -> AuroraX blobs in ~/iav-extracted (`<base>_<idx>.bin`)
                    or raw copies (`raw_<name>.bin`)
  * audio packs      -> all `.mpc` decoded to WAV in ~/iav-cache/audio
  * iav_data.amz     -> every header entry extracted to ~/iav-cache/amz
  * cache            -> textures / tables / lang counts

Exit code 0 when everything is accounted for.
"""
from __future__ import annotations

import os
import struct
import sys
from pathlib import Path

HOME = Path.home()
ASSETS = HOME / "apks/iav_assets/assets"
EXTRACTED = HOME / "iav-extracted"
CACHE = HOME / "iav-cache"


def parse_aurora_count(data: bytes):
    if len(data) < 10:
        return None
    count, _version = struct.unpack_from("<HI", data, 0)
    if count == 0 or count > 100000 or 6 + 4 * (count + 1) > len(data):
        return None
    offsets = struct.unpack_from(f"<{count + 1}I", data, 6)
    if offsets[0] < 6 + 4 * (count + 1) or offsets[-1] > len(data):
        return None
    if any(offsets[i] > offsets[i + 1] for i in range(count)):
        return None
    return count


def amz_entries_from_eocd(data: bytes) -> list[str]:
    """List the entry names of embedded single-entry ZIPs (same scan as amz.rs)."""
    names: list[str] = []
    pos = 0
    while True:
        eocd = data.find(b"PK\x05\x06", pos)
        if eocd < 0 or eocd + 22 > len(data):
            break
        pos = eocd + 4
        total, cd_size, cd_off = struct.unpack_from("<HII", data, eocd + 10)
        if total == 0 or cd_size == 0 or eocd < cd_size:
            continue
        cd_abs = eocd - cd_size
        zip_start = cd_abs - cd_off
        if zip_start < 0:
            continue
        cd = cd_abs
        for _ in range(total):
            if cd + 46 > len(data) or data[cd : cd + 4] != b"PK\x01\x02":
                break
            name_len = struct.unpack_from("<H", data, cd + 28)[0]
            extra_len, comment_len = struct.unpack_from("<HH", data, cd + 30)
            names.append(data[cd + 46 : cd + 46 + name_len].decode("latin1"))
            cd += 46 + name_len + extra_len + comment_len
    return names


def main() -> int:
    ok = True

    files = sorted(
        f for f in ASSETS.iterdir() if f.is_file() and f.name.split(".")[0].isdigit()
    )
    groups: dict[str, list[Path]] = {}
    for f in files:
        base = f.name[:-3] if len(f.name) >= 4 and f.name[-3:].isdigit() else f.name
        groups.setdefault(base, []).append(f)

    blob_files = {p.name for p in EXTRACTED.glob("*.bin")}
    aurora_groups = raw_groups = 0
    expected_blobs = 0
    missing_blobs: list[str] = []
    for base, parts in sorted(groups.items()):
        parts.sort(key=lambda p: p.name)
        data = b"".join(p.read_bytes() for p in parts)
        count = parse_aurora_count(data)
        if count is None:
            raw_groups += 1
            if f"raw_{base}.bin" not in blob_files:
                missing_blobs.append(f"raw_{base}.bin")
            continue
        aurora_groups += 1
        stem = f"{base}.pak" if len(parts) > 1 else parts[0].name
        for i in range(count):
            expected_blobs += 1
            if f"{stem}_{i:03d}.bin" not in blob_files:
                missing_blobs.append(f"{stem}_{i:03d}.bin")

    print(f"assets: {len(groups)} groups = {aurora_groups} aurorax + {raw_groups} raw")
    print(f"  aurorax blobs expected: {expected_blobs}, missing: {len(missing_blobs)}")
    if missing_blobs:
        ok = False
        print("  MISSING:", ", ".join(missing_blobs[:20]))

    # Audio: every .mpc inside the DLC pack must have a WAV.
    audio_dir = CACHE / "audio"
    wavs = {p.stem for p in audio_dir.glob("*.wav")}
    splits = [CACHE / "amz" / f"20.split_{i:04d}" for i in range(1, 7)]
    missing_wavs: list[str] = []
    if all(p.exists() for p in splits):
        import io
        import zipfile

        blob = b"".join(p.read_bytes() for p in splits)
        k = blob.find(b"PK\x03\x04")
        zf = zipfile.ZipFile(io.BytesIO(blob[k:]))
        for n in zf.namelist():
            if n.lower().endswith(".mpc") and Path(n).stem not in wavs:
                missing_wavs.append(n)
    print(f"audio: {len(wavs)} wav, missing from pack: {len(missing_wavs)}")
    if missing_wavs:
        ok = False
        print("  MISSING:", ", ".join(missing_wavs[:20]))

    # AMZ header entries vs extracted files.
    amz_file = ASSETS / "iav_data.amz"
    amz_dir = CACHE / "amz"
    names = amz_entries_from_eocd(amz_file.read_bytes())
    have = {p.name for p in amz_dir.iterdir()} if amz_dir.exists() else set()
    missing_amz = [n for n in names if n.replace("/", "_") not in have]
    print(f"amz: {len(names)} entries, missing: {len(missing_amz)}")
    if missing_amz:
        ok = False
        print("  MISSING:", ", ".join(missing_amz[:20]))

    textures = len(list((CACHE / "textures").glob("*.png")))
    tables = len(list((CACHE / "tables").glob("*.bin")))
    langs = len(list((CACHE / "lang").glob("*.bin")))
    print(f"cache: {textures} textures, {tables} tables, {langs} lang files")

    print("RESULT:", "OK - all game files extracted" if ok else "INCOMPLETE")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
