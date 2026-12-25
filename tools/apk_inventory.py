#!/usr/bin/env python3
"""Produce a structural inventory of an Ice Age Village APK.

Usage:
    python3 tools/apk_inventory.py <apk> [--out research/apk-inventory.json]

Uses only the standard library: reads the ZIP table, parses the binary
AndroidManifest.xml for package/version metadata and lists libs/assets.
"""
from __future__ import annotations

import hashlib
import json
import re
import shutil
import struct
import subprocess
import sys
import zipfile
from pathlib import Path

PACKAGE_HINTS = ("com.gameloft", "libiceage", "iceage")


def parse_manifest(data: bytes) -> dict:
    """Best-effort string/attribute extraction from the binary AXML."""
    strings: list[str] = []
    # AXML string pool: UTF-16LE strings are common for package/version.
    for m in re.finditer(rb"(?:[\x20-\x7e]\x00){3,}", data):
        strings.append(m.group().decode("utf-16le", "ignore"))
    # UTF-8 pool entries
    for m in re.finditer(rb"(?:[\x20-\x7e]){4,}", data):
        strings.append(m.group().decode("ascii", "ignore"))
    uniq = list(dict.fromkeys(strings))
    pkg = next((s for s in uniq if s.startswith("com.gameloft.")), None)
    version_name = None
    version_code = None
    for i, s in enumerate(uniq):
        if s == "versionName" and i + 1 < len(uniq):
            version_name = uniq[i + 1]
        if s == "versionCode" and i + 1 < len(uniq):
            m = re.match(r"^\d+$", uniq[i + 1])
            if m:
                version_code = uniq[i + 1]
    return {
        "package": pkg,
        "versionName_hint": version_name,
        "versionCode_hint": version_code,
        "activity_hint": next((s for s in uniq if s.endswith(".MainActivity")), None),
        "string_count": len(uniq),
    }


def read_badging(apk: Path) -> dict:
    """Use aapt from the Android SDK when available for authoritative metadata."""
    aapt = shutil.which("aapt") or next(
        (str(p) for p in Path.home().glob("android-sdk/build-tools/*/aapt") if p.exists()), None
    )
    if not aapt:
        return {}
    try:
        out = subprocess.check_output([aapt, "dump", "badging", str(apk)], stderr=subprocess.DEVNULL, text=True)
    except (subprocess.SubprocessError, OSError):
        return {}
    res = {}
    m = re.search(r"package: name='([^']+)' versionCode='([^']+)' versionName='([^']+)'", out)
    if m:
        res.update(package=m.group(1), versionCode=m.group(2), versionName=m.group(3))
    m = re.search(r"sdkVersion:'([^']+)'", out)
    if m:
        res["minSdk"] = m.group(1)
    m = re.search(r"targetSdkVersion:'([^']+)'", out)
    if m:
        res["targetSdk"] = m.group(1)
    return res


def inventory(apk: Path) -> dict:
    out: dict = {
        "apk": apk.name,
        "size": apk.stat().st_size,
        "sha256": hashlib.sha256(apk.read_bytes()).hexdigest(),
    }
    with zipfile.ZipFile(apk) as z:
        infos = z.infolist()
        names = [i.filename for i in infos]
        out["entry_count"] = len(infos)
        out["uncompressed_size"] = sum(i.file_size for i in infos)
        out["classes_dex"] = sorted(n for n in names if re.match(r"classes\d*\.dex$", n))
        out["assets_root"] = sorted(
            n for n in names if n.startswith("assets/") and n.count("/") == 1
        )
        libs = [n for n in names if n.startswith("lib/")]
        out["abi_libs"] = {
            "/".join(n.split("/")[1:2]): sorted(x for x in libs if x.startswith("lib/" + n.split("/")[1] + "/"))
            for n in libs
        }
        out["manifest"] = parse_manifest(z.read("AndroidManifest.xml"))
        badging = read_badging(apk)
        if badging:
            out["manifest"].update(badging)
        out["notable_assets"] = sorted(
            n for n in names if any(k in n.lower() for k in PACKAGE_HINTS)
        )
    return out


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 1
    apk = Path(sys.argv[1])
    out_path = Path("research/apk-inventory.json")
    for i, a in enumerate(sys.argv):
        if a == "--out" and i + 1 < len(sys.argv):
            out_path = Path(sys.argv[i + 1])
    data = inventory(apk)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
    print(f"inventaire écrit: {out_path}")
    print(f"  package: {data['manifest']['package']}")
    print(f"  classes.dex: {len(data['classes_dex'])}, assets: {len(data['assets_root'])}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
