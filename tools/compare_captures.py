#!/usr/bin/env python3
"""Compare two screenshots (original emulator vs Reborn) without external deps.

Pure stdlib PNG reader/writer (8-bit RGB/RGBA, non-interlaced) + pixel diff.

Usage:
    python3 tools/compare_captures.py ORIGINAL.png REBORN.png [--diff OUT.png]
                                      [--threshold 8] [--crop X,Y,W,H]

Exit code 0 if images have the same size, 1 if dimensions differ, 2 on error.
Outputs JSON summary on stdout:
    {"width":1920,"height":1080,"mae":...,"psnr":...,"diff_ratio":...,"max_diff":...}
"""

import argparse
import json
import struct
import sys
import zlib


def read_png(path):
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: not a PNG")
    pos = 8
    width = height = bit_depth = color_type = interlace = None
    idat = bytearray()
    palette = None
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        ctype = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, _, _, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
        elif ctype == b"PLTE":
            palette = [tuple(chunk[i : i + 3]) for i in range(0, len(chunk), 3)]
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
    if bit_depth != 8 or interlace != 0:
        raise ValueError(f"{path}: unsupported PNG (depth {bit_depth}, interlace {interlace})")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color_type)
    if channels is None:
        raise ValueError(f"{path}: unsupported color type {color_type}")
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    rows = []
    prev = bytearray(stride)
    rp = 0
    for _ in range(height):
        ftype = raw[rp]
        rp += 1
        line = bytearray(raw[rp : rp + stride])
        rp += stride
        for i in range(stride):
            a = line[i - channels] if i >= channels else 0
            b = prev[i]
            c = prev[i - channels] if i >= channels else 0
            if ftype == 1:
                line[i] = (line[i] + a) & 0xFF
            elif ftype == 2:
                line[i] = (line[i] + b) & 0xFF
            elif ftype == 3:
                line[i] = (line[i] + ((a + b) >> 1)) & 0xFF
            elif ftype == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pred) & 0xFF
        rows.append(line)
        prev = line

    # Normalize to RGB bytes.
    rgb = bytearray(width * height * 3)
    o = 0
    for row in rows:
        if color_type == 2:
            rgb[o : o + width * 3] = row
            o += width * 3
        elif color_type == 6:
            for x in range(width):
                rgb[o : o + 3] = row[x * 4 : x * 4 + 3]
                o += 3
        elif color_type == 0:
            for x in range(width):
                v = row[x]
                rgb[o : o + 3] = bytes((v, v, v))
                o += 3
        elif color_type == 4:
            for x in range(width):
                v = row[x * 2]
                rgb[o : o + 3] = bytes((v, v, v))
                o += 3
        elif color_type == 3:
            for x in range(width):
                rgb[o : o + 3] = bytes(palette[row[x]])
                o += 3
    return width, height, rgb


def write_png(path, width, height, rgb):
    raw = bytearray()
    stride = width * 3
    for y in range(height):
        raw.append(0)
        raw.extend(rgb[y * stride : (y + 1) * stride])

    def chunk(ctype, payload):
        return (
            struct.pack(">I", len(payload))
            + ctype
            + payload
            + struct.pack(">I", zlib.crc32(ctype + payload) & 0xFFFFFFFF)
        )

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 6))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def crop_rgb(width, height, rgb, crop):
    x, y, w, h = crop
    if x < 0 or y < 0 or x + w > width or y + h > height:
        raise ValueError(f"crop {crop} out of bounds {width}x{height}")
    out = bytearray(w * h * 3)
    for row in range(h):
        src = ((y + row) * width + x) * 3
        out[row * w * 3 : (row + 1) * w * 3] = rgb[src : src + w * 3]
    return w, h, out


def compare(width, height, a, b, threshold):
    total = width * height
    diff_pixels = 0
    sum_abs = 0
    max_diff = 0
    diff_rgb = bytearray(30 * total)
    for i in range(total):
        r1, g1, b1 = a[i * 3], a[i * 3 + 1], a[i * 3 + 2]
        r2, g2, b2 = b[i * 3], b[i * 3 + 1], b[i * 3 + 2]
        d = max(abs(r1 - r2), abs(g1 - g2), abs(b1 - b2))
        sum_abs += abs(r1 - r2) + abs(g1 - g2) + abs(b1 - b2)
        if d > max_diff:
            max_diff = d
        if d > threshold:
            diff_pixels += 1
            diff_rgb[i * 3] = 255
            diff_rgb[i * 3 + 1] = 0
            diff_rgb[i * 3 + 2] = 0
        else:
            # dimmed copy of the original
            diff_rgb[i * 3] = r1 // 3
            diff_rgb[i * 3 + 1] = g1 // 3
            diff_rgb[i * 3 + 2] = b1 // 3
    mae = sum_abs / (total * 3)
    mse = sum(
        (a[i * 3] - b[i * 3]) ** 2
        + (a[i * 3 + 1] - b[i * 3 + 1]) ** 2
        + (a[i * 3 + 2] - b[i * 3 + 2]) ** 2
        for i in range(total)
    ) / (total * 3)
    psnr = float("inf") if mse == 0 else 10 * __import__("math").log10(255 * 255 / mse)
    return {
        "width": width,
        "height": height,
        "mae": round(mae, 3),
        "psnr": round(psnr, 2) if psnr != float("inf") else "inf",
        "diff_ratio": round(diff_pixels / total, 5),
        "max_diff": max_diff,
    }, diff_rgb


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("original")
    ap.add_argument("reborn")
    ap.add_argument("--diff", help="write diff image (red = differing pixels)")
    ap.add_argument("--threshold", type=int, default=8, help="per-channel diff threshold")
    ap.add_argument("--crop", help="X,Y,W,H applied to both images")
    args = ap.parse_args()

    try:
        w1, h1, rgb1 = read_png(args.original)
        w2, h2, rgb2 = read_png(args.reborn)
        if (w1, h1) != (w2, h2):
            print(json.dumps({"error": "size mismatch", "original": [w1, h1], "reborn": [w2, h2]}))
            return 1
        if args.crop:
            crop = tuple(int(v) for v in args.crop.split(","))
            w1, h1, rgb1 = crop_rgb(w1, h1, rgb1, crop)
            w2, h2, rgb2 = crop_rgb(w2, h2, rgb2, crop)
        summary, diff_rgb = compare(w1, h1, rgb1, rgb2, args.threshold)
        if args.diff:
            write_png(args.diff, w1, h1, diff_rgb)
        print(json.dumps(summary))
        return 0
    except Exception as exc:  # noqa: BLE001
        print(json.dumps({"error": str(exc)}))
        return 2


if __name__ == "__main__":
    sys.exit(main())
