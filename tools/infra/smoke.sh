#!/usr/bin/env bash
# Run only a synthetic atlas in an isolated profile, even inside agent worktrees.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/textures"
python3 - "$tmp/textures/sample.png" <<'PY'
import struct
import sys
import zlib
from pathlib import Path


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


header = struct.pack(">IIBBBBB", 32, 32, 8, 2, 0, 0, 0)
pixels = (b"\x00" + bytes([38, 91, 178]) * 32) * 32
Path(sys.argv[1]).write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
                              + chunk(b"IDAT", zlib.compress(pixels)) + chunk(b"IEND", b""))
PY
export HOME=$tmp REBORN_SAVE="$tmp/save/map" REBORN_EXTRACTED="$tmp/empty"
export REBORN_LOG_FILE="$tmp/smoke.log" REBORN_MODS=docs/mod-example.json LIBGL_ALWAYS_SOFTWARE=1
python3 tools/infra/project.py bench "$tmp" --binary "${1:-target/debug/reborn-app}" --mode 0 --frames 120
grep -q 'mod loaded: lavande' "$tmp/smoke.log"
