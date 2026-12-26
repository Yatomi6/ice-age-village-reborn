#!/usr/bin/env python3
"""Extract the original sound pack (assets 20000..20003) into a local cache.

The 4 asset chunks form one ZIP archive with the soundpack XML at the start of
the first chunk. The `.mpc` entries are Musepack SV8 streams; they are decoded
to 16-bit PCM WAV with ffmpeg (build-time only, the cache is local and outside
the git repository).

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


def main() -> int:
    home = Path(os.environ.get("HOME", "."))
    assets = Path(sys.argv[1]) if len(sys.argv) > 1 else home / "apks/iav_assets/assets"
    cache = Path(sys.argv[2]) if len(sys.argv) > 2 else home / "iav-cache"
    out_dir = cache / "audio"
    out_dir.mkdir(parents=True, exist_ok=True)

    blob = b"".join((assets / c).read_bytes() for c in CHUNKS)
    i = blob.find(b"<?xml")
    j = blob.find(b"</soundpack>")
    if i < 0 or j < 0:
        print("soundpack XML not found", file=sys.stderr)
        return 1
    xml = blob[i : j + len(b"</soundpack>")].decode("utf-8", "replace")

    entries = []
    for m in re.finditer(r"<sound\s+([^>]*?)/?>", xml):
        attrs = dict(re.findall(r'(\w+)="([^"]*)"', m.group(1)))
        entries.append(attrs)

    zf = zipfile.ZipFile(io.BytesIO(blob))
    tmp = Path(tempfile.mkdtemp(prefix="iav-audio-"))
    zf.extractall(tmp)

    done = {}
    rows = []
    for e in entries:
        fn = e.get("filename", "")
        label = e.get("label", Path(fn).stem)
        src = tmp / fn
        if not src.exists():
            continue
        if fn not in done:
            wav_name = Path(fn).stem + ".wav"
            dst = out_dir / wav_name
            if src.suffix.lower() == ".mpc":
                subprocess.run(
                    ["ffmpeg", "-y", "-loglevel", "error", "-i", str(src),
                     "-ac", "2", "-ar", "44100", "-c:a", "pcm_s16le", str(dst)],
                    check=True,
                )
            else:
                continue
            done[fn] = wav_name
        rows.append((label, done[fn], e.get("loop", "no"), e.get("bus", ""),
                     e.get("bank", ""), e.get("group", "")))

    manifest = out_dir / "manifest.tsv"
    with manifest.open("w") as f:
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"audio: {len(done)} files -> {out_dir} ({len(rows)} sound entries)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
