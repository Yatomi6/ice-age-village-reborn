#!/usr/bin/env python3
"""Extract the original sound packs into a local cache.

Two sources are merged:

1. APK base pack: assets 20000..20003 (102 `.mpc`).
2. DLC pack inside `iav_data.amz`: entries `20.split_0001..0006`
   (381 `.mpc`, includes the base ones).

The `.mpc` entries are Musepack SV8 streams; they are decoded to 16-bit PCM WAV
with ffmpeg (build-time only, the cache is local and outside the git repo).

Usage: audio_extract.py [assets_dir] [cache_dir]
Defaults: ~/apks/iav_assets/assets , ~/iav-cache
Output: <cache>/audio/<name>.wav and <cache>/audio/manifest.tsv
Manifest columns: label, wav, loop (yes/no), bus, bank, group
"""
import io
import os
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

CHUNKS = ["20000", "20001", "20002", "20003"]
AMZ_SPLITS = [f"20.split_{i:04d}" for i in range(1, 7)]


def load_pack(blob: bytes):
    """Return (entries, zipfile) from a concatenated pack blob, or (None, None)."""
    i = blob.find(b"<?xml")
    j = blob.find(b"</soundpack>")
    k = blob.find(b"PK\x03\x04")
    if i < 0 or j < 0 or k < 0:
        return None, None
    xml = blob[i : j + len(b"</soundpack>")].decode("utf-8", "replace")
    entries = []
    for m in re.finditer(r"<sound\s+([^>]*?)/?>", xml):
        attrs = dict(re.findall(r'(\w+)="([^"]*)"', m.group(1)))
        entries.append(attrs)
    try:
        zf = zipfile.ZipFile(io.BytesIO(blob[k:]))
    except zipfile.BadZipFile:
        return None, None
    return entries, zf


def main() -> int:
    home = Path(os.environ.get("HOME", "."))
    assets = Path(sys.argv[1]) if len(sys.argv) > 1 else home / "apks/iav_assets/assets"
    cache = Path(sys.argv[2]) if len(sys.argv) > 2 else home / "iav-cache"
    out_dir = cache / "audio"
    out_dir.mkdir(parents=True, exist_ok=True)

    packs = []

    # DLC pack from the .amz (richest), if already extracted.
    amz_dir = cache / "amz"
    splits = [amz_dir / s for s in AMZ_SPLITS]
    if all(p.exists() for p in splits):
        blob = b"".join(p.read_bytes() for p in splits)
        packs.append(("amz", blob))

    # Base APK pack.
    if all((assets / c).exists() for c in CHUNKS):
        packs.append(("apk", b"".join((assets / c).read_bytes() for c in CHUNKS)))

    if not packs:
        print("no sound pack found", file=sys.stderr)
        return 1

    tmp = Path(tempfile.mkdtemp(prefix="iav-audio-"))
    rows = []
    seen_names = set()
    done = {}
    for key, blob in packs:
        entries, zf = load_pack(blob)
        if not entries or zf is None:
            print(f"pack {key}: unreadable, skipped", file=sys.stderr)
            continue
        sub = tmp / key
        sub.mkdir(parents=True, exist_ok=True)
        zf.extractall(sub)
        print(f"pack {key}: {len(entries)} sound entries, {len(zf.namelist())} files")
        for e in entries:
            fn = e.get("filename", "")
            label = e.get("label", Path(fn).stem)
            if fn in seen_names:
                continue
            src = sub / fn
            if not src.exists():
                continue
            seen_names.add(fn)
            if src.suffix.lower() != ".mpc":
                continue
            wav_name = Path(fn).stem + ".wav"
            dst = out_dir / wav_name
            if fn not in done:
                subprocess.run(
                    ["ffmpeg", "-y", "-loglevel", "error", "-i", str(src),
                     "-ac", "2", "-ar", "44100", "-c:a", "pcm_s16le", str(dst)],
                    check=True,
                )
                done[fn] = wav_name
            rows.append((label, done[fn], e.get("loop", "no"), e.get("bus", ""),
                         e.get("bank", ""), e.get("group", "")))

    # Anything else shipped in the packs (soundsInfo.dat, *.vxn) is copied as-is.
    extra_dir = out_dir / "extra"
    extra_dir.mkdir(parents=True, exist_ok=True)
    for key, blob in packs:
        entries, zf = load_pack(blob)
        if zf is None:
            continue
        for n in zf.namelist():
            if not n.lower().endswith(".mpc"):
                dst = extra_dir / Path(n).name
                dst.write_bytes(zf.read(n))
        # Convert .mpc entries that are not listed in the soundpack XML
        # (e.g. sfx_roulette_tick.mpc) so every shipped sound is extracted.
        for n in zf.namelist():
            if not n.lower().endswith(".mpc"):
                continue
            if n in seen_names:
                continue
            seen_names.add(n)
            dst = out_dir / (Path(n).stem + ".wav")
            subprocess.run(
                ["ffmpeg", "-y", "-loglevel", "error", "-i", str(Path(tmp) / key / n),
                 "-ac", "2", "-ar", "44100", "-c:a", "pcm_s16le", str(dst)],
                check=True,
            )
            done[n] = dst.name
            rows.append((Path(n).stem, dst.name, "no", "Master", "", "extra"))

    manifest = out_dir / "manifest.tsv"
    with manifest.open("w") as f:
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"audio: {len(done)} files -> {out_dir} ({len(rows)} sound entries)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
