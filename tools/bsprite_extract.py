#!/usr/bin/env python3
"""Decode Gameloft/AuroraX BSPRITE ETC1 textures into RGBA PNG files.

Extracted ``*.bin`` blobs that start with the BSPRITE signature
``df 05 31 8d 4d 28 00 02`` consist of a small metadata header followed by
two standard ETC1 planes, each prefixed with its little-endian byte length
(width * height / 2). See research/05-bsprite-v5.md.

Usage:
    python3 tools/bsprite_extract.py --input ~/iav-extracted \
        --output ~/iav-extracted/textures
    python3 tools/bsprite_extract.py --input dir --output dir --only 54_001.bin
"""

from __future__ import annotations

import argparse
import json
import struct
import sys
import zlib
from pathlib import Path

MAGIC = b"\xdf\x051\x8d"

# ETC1 modifier tables (index bits -> per-channel delta).
MODIFIERS = (
    (2, 8, -2, -8),
    (5, 17, -5, -17),
    (9, 29, -9, -29),
    (13, 42, -13, -42),
    (18, 60, -18, -60),
    (24, 80, -24, -80),
    (33, 106, -33, -106),
    (47, 183, -47, -183),
)


def _clamp(x: int) -> int:
    return 0 if x < 0 else 255 if x > 255 else x


def _c4(v: int) -> int:
    v &= 0xF
    return (v << 4) | v


def _c5(v: int) -> int:
    v &= 0x1F
    return (v << 3) | (v >> 2)


def decode_etc1(data: bytes, width: int, height: int | None = None) -> bytearray:
    """Decode an ETC1 stream into a width*height*3 RGB buffer."""
    if height is None:
        height = width
    out = bytearray(width * height * 3)
    bw = width // 4
    bh = height // 4
    nblocks = min(len(data) // 8, bw * bh)
    for bi in range(nblocks):
        by = bi // bw
        bx = bi % bw
        b = data[bi * 8 : bi * 8 + 8]
        ctrl = struct.unpack(">I", b[0:4])[0]
        pix = struct.unpack(">I", b[4:8])[0]
        flip = ctrl & 1
        if (ctrl >> 1) & 1:  # differential mode
            r = (ctrl >> 27) & 31
            dr = (ctrl >> 24) & 7
            g = (ctrl >> 19) & 31
            dg = (ctrl >> 16) & 7
            bl = (ctrl >> 11) & 31
            db = (ctrl >> 8) & 7
            if dr > 3:
                dr -= 8
            if dg > 3:
                dg -= 8
            if db > 3:
                db -= 8
            r2 = (r + dr) & 31
            g2 = (g + dg) & 31
            b2 = (bl + db) & 31
            c1 = (_c5(r), _c5(g), _c5(bl))
            c2 = (_c5(r2), _c5(g2), _c5(b2))
        else:  # individual mode
            c1 = (
                _c4(ctrl >> 28),
                _c4(ctrl >> 20),
                _c4(ctrl >> 12),
            )
            c2 = (
                _c4(ctrl >> 24),
                _c4(ctrl >> 16),
                _c4(ctrl >> 8),
            )
        t1 = (ctrl >> 5) & 7
        t2 = (ctrl >> 2) & 7
        for px in range(4):
            for py in range(4):
                if flip:
                    left = py < 2
                else:
                    left = px < 2
                base, table = (c1, t1) if left else (c2, t2)
                bit = px * 4 + py
                msb = (pix >> (16 + bit)) & 1
                lsb = (pix >> bit) & 1
                delta = MODIFIERS[table][(msb << 1) | lsb]
                o = ((by * 4 + py) * width + bx * 4 + px) * 3
                out[o] = _clamp(base[0] + delta)
                out[o + 1] = _clamp(base[1] + delta)
                out[o + 2] = _clamp(base[2] + delta)
    return out


def write_png_rgba(
    path: Path, width: int, height: int, rgb: bytearray, alpha_rgb: bytearray
) -> None:
    """Write an RGBA PNG (colour type 6) from an RGB buffer and a grayscale alpha plane."""
    rows = []
    for y in range(height):
        row = bytearray(1 + width * 4)  # filter byte 0
        src = y * width * 3
        dst = 1
        for x in range(width):
            row[dst] = rgb[src]
            row[dst + 1] = rgb[src + 1]
            row[dst + 2] = rgb[src + 2]
            row[dst + 3] = alpha_rgb[(y * width + x) * 3]
            src += 3
            dst += 4
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(tag: bytes, payload: bytes) -> bytes:
        return (
            struct.pack(">I", len(payload))
            + tag
            + payload
            + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw, 6))
        + chunk(b"IEND", b"")
    )
    path.write_bytes(png)


_POW2 = (64, 128, 256, 512, 1024, 2048, 4096)


def infer_size(size: int, data: bytes) -> tuple[int, int, int] | None:
    """Locate a two-plane header whose lengths exactly account for the file."""
    if size != len(data):
        return None
    pos = data.find(b"\x01", len(MAGIC))
    while 0 <= pos <= size - 14:
        w, h, fmt, n = struct.unpack_from("<HHBI", data, pos + 1)
        if (fmt == 2 and n and w % 4 == h % 4 == 0 and w * h == 2 * n
                and pos + 14 + 2 * n == size
                and struct.unpack_from("<I", data, pos + 10 + n)[0] == n):
            return w, h, pos + 10
        pos = data.find(b"\x01", pos + 1)
    return None


def extract_blob(src: Path, out_dir: Path, manifest: list) -> bool:
    data = src.read_bytes()
    if not data.startswith(MAGIC):
        return False
    info = infer_size(len(data), data)
    if info is None:
        return False
    width, height, hl = info
    plane_size = width * height // 2
    colour = data[hl : hl + plane_size]
    alpha = data[hl + plane_size + 4:]
    rgb = decode_etc1(colour, width, height)
    alpha_rgb = decode_etc1(alpha, width, height)
    out_path = out_dir / (src.stem + ".png")
    write_png_rgba(out_path, width, height, rgb, alpha_rgb)
    manifest.append(
        {
            "source": src.name,
            "output": out_path.name,
            "width": width,
            "height": height,
            "header_bytes": hl,
            "format": "ETC1 colour + ETC1 alpha (length-prefixed)",
        }
    )
    return True


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--input", required=True, help="directory with extracted blobs")
    ap.add_argument("--output", required=True, help="directory for PNG output")
    ap.add_argument("--only", action="append", default=None, help="only this blob filename")
    ap.add_argument("--manifest", default=None, help="path for JSON manifest")
    args = ap.parse_args()

    in_dir = Path(args.input).expanduser()
    out_dir = Path(args.output).expanduser()
    out_dir.mkdir(parents=True, exist_ok=True)
    files = sorted(in_dir.glob("*.bin"))
    if args.only:
        wanted = set(args.only)
        files = [f for f in files if f.name in wanted]

    manifest: list = []
    count = 0
    for src in files:
        try:
            if extract_blob(src, out_dir, manifest):
                count += 1
                print(
                    f"{src.name} -> {manifest[-1]['output']} "
                    f"({manifest[-1]['width']}x{manifest[-1]['height']}, hdr {manifest[-1]['header_bytes']})"
                )
        except Exception as exc:  # noqa: BLE001
            print(f"WARN {src.name}: {exc}", file=sys.stderr)
    if args.manifest:
        Path(args.manifest).write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"extracted {count} texture(s) from {len(files)} candidate(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
