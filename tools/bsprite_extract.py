#!/usr/bin/env python3
"""Decode Gameloft/AuroraX BSPRITE ETC1 textures into RGBA PNG files.

Extracted ``*.bin`` blobs that start with the BSPRITE signature
``df 05 31 8d 4d 28 00 02`` consist of a small metadata header followed by
two ETC1 planes: colour first, then alpha. Each plane is ``w * w`` bytes
(8 bytes per 4x4 block) and the image is square with a power-of-two size
(256/512/1024/2048).

Empirical quirk discovered on Ice Age Village assets:
  * the colour plane stores each ETC1 block as [pixel-index dword][control
    dword] (the two 4-byte words are swapped relative to the ETC1 spec),
  * the alpha plane uses the standard order [control dword][pixel-index].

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
CANDS = (2048, 1024, 512, 256)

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


def _swap_block_words(buf: bytes) -> bytes:
    return b"".join(buf[i + 4 : i + 8] + buf[i : i + 4] for i in range(0, len(buf), 8))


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


def _block_rgb(data: bytes, bi: int) -> tuple[int, ...]:
    b = data[bi * 8 : bi * 8 + 8]
    ctrl = struct.unpack(">I", b[0:4])[0]
    pix = struct.unpack(">I", b[4:8])[0]
    flip = ctrl & 1
    if (ctrl >> 1) & 1:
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
        c1 = (_c5(r), _c5(g), _c5(bl))
        c2 = (_c5((r + dr) & 31), _c5((g + dg) & 31), _c5((bl + db) & 31))
    else:
        c1 = (_c4(ctrl >> 28), _c4(ctrl >> 20), _c4(ctrl >> 12))
        c2 = (_c4(ctrl >> 24), _c4(ctrl >> 16), _c4(ctrl >> 8))
    t1 = (ctrl >> 5) & 7
    t2 = (ctrl >> 2) & 7
    px = [0] * 48  # 4x4 RGB
    for x in range(4):
        for y in range(4):
            left = (y < 2) if flip else (x < 2)
            base, table = (c1, t1) if left else (c2, t2)
            bit = x * 4 + y
            delta = MODIFIERS[table][(((pix >> (16 + bit)) & 1) << 1) | ((pix >> bit) & 1)]
            o = (y * 4 + x) * 3
            px[o] = _clamp(base[0] + delta)
            px[o + 1] = _clamp(base[1] + delta)
            px[o + 2] = _clamp(base[2] + delta)
    return tuple(px)


def seam_score(data: bytes, width: int, height: int) -> float:
    """Average colour jump across 4x4 block seams; lower means the layout fits."""
    bw = width // 4
    bh = height // 4
    total = 0
    n = 0
    # horizontal seams (block-to-block across x)
    for bi in range(0, min(len(data) // 8, bw * bh), max(1, (bw * bh) // 200)):
        bx = bi % bw
        by = bi // bw
        if bx + 1 >= bw:
            continue
        a = _block_rgb(data, bi)
        bnext = _block_rgb(data, bi + 1)
        for y in range(4):
            ai = (y * 4 + 3) * 3
            bi2 = (y * 4) * 3
            total += abs(a[ai] - bnext[bi2]) + abs(a[ai + 1] - bnext[bi2 + 1]) + abs(a[ai + 2] - bnext[bi2 + 2])
            n += 1
        # vertical seam
        if by + 1 < bh:
            bdown = _block_rgb(data, bi + bw)
            for x in range(4):
                ai = (3 * 4 + x) * 3
                bi2 = x * 3
                total += abs(a[ai] - bdown[bi2]) + abs(a[ai + 1] - bdown[bi2 + 1]) + abs(a[ai + 2] - bdown[bi2 + 2])
                n += 1
    return total / max(1, n)


def infer_size(size: int, data: bytes) -> tuple[int, int, int] | None:
    """Return (width, height, header_length) or None.

    Tries power-of-two payload areas that leave a header smaller than 70% of
    the file, and picks the (area, aspect) whose 4x4 block seam continuity is
    best. Most textures fit the largest area immediately; a few padded headers
    (e.g. 48_009) need the next smaller area.
    """
    best = None
    area = 1 << (size.bit_length() - 1)
    while area >= 32 * 32:
        hl = size - area
        if hl >= 0 and hl <= int(size * 0.7):
            colour = _swap_block_words(data[hl : hl + area // 2])
            dim = 32
            while dim <= area // 32:
                if area % dim == 0:
                    w = dim
                    h = area // dim
                    score = seam_score(colour, w, h)
                    if best is None or score < best[0]:
                        best = (score, w, h, hl)
                dim *= 2
            if best is not None and best[0] < 45.0:
                break
        area //= 2
    if best is None:
        return None
    return best[1], best[2], best[3]


def extract_blob(src: Path, out_dir: Path, manifest: list) -> bool:
    data = src.read_bytes()
    if not data.startswith(MAGIC):
        return False
    info = infer_size(len(data), data)
    if info is None:
        return False
    width, height, hl = info
    plane_size = width * height // 2
    if hl + plane_size * 2 > len(data):
        return False
    colour = data[hl : hl + plane_size]
    alpha = data[hl + plane_size : hl + plane_size * 2]
    rgb = decode_etc1(_swap_block_words(colour), width, height)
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
            "format": "ETC1 colour (byte-swapped block dwords) + ETC1 alpha",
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
