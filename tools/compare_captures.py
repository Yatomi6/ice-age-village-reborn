#!/usr/bin/env python3
"""Compare one PNG pair or a JSON scenario. See research/20-comparison-harness.md."""

import argparse
import json
import math
from pathlib import Path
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
        if pos > len(data) or zlib.crc32(ctype + chunk) != struct.unpack_from(">I", data, pos - 4)[0]:
            raise ValueError(f"{path}: truncated chunk or invalid CRC")
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, compression, filtering, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
        elif ctype == b"PLTE":
            palette = [tuple(chunk[i : i + 3]) for i in range(0, len(chunk), 3)]
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
    else:
        raise ValueError(f"{path}: missing IEND")
    if not width or not height or compression or filtering:
        raise ValueError(f"{path}: invalid PNG header")
    if bit_depth != 8 or interlace != 0:
        raise ValueError(f"{path}: unsupported PNG (depth {bit_depth}, interlace {interlace})")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color_type)
    if channels is None:
        raise ValueError(f"{path}: unsupported color type {color_type}")
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    if len(raw) != height * (stride + 1):
        raise ValueError(f"{path}: invalid scanline data")
    rows = []
    prev = bytearray(stride)
    rp = 0
    for _ in range(height):
        ftype = raw[rp]
        rp += 1
        line = bytearray(raw[rp : rp + stride])
        rp += stride
        if ftype > 4:
            raise ValueError(f"{path}: invalid PNG filter")
        for i in range(stride if ftype else 0):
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
                if not palette or row[x] >= len(palette) or len(palette[row[x]]) != 3:
                    raise ValueError(f"{path}: invalid palette")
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
    if w <= 0 or h <= 0 or x < 0 or y < 0 or x + w > width or y + h > height:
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
    sum_squared = 0
    diff_rgb = bytearray(3 * total)
    for i in range(total):
        r1, g1, b1 = a[i * 3], a[i * 3 + 1], a[i * 3 + 2]
        r2, g2, b2 = b[i * 3], b[i * 3 + 1], b[i * 3 + 2]
        dr, dg, db = abs(r1 - r2), abs(g1 - g2), abs(b1 - b2)
        d = max(dr, dg, db)
        sum_abs += dr + dg + db
        sum_squared += dr * dr + dg * dg + db * db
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
    mse = sum_squared / (total * 3)
    psnr = round(10 * math.log10(255 * 255 / mse), 2) if mse else "inf"
    return {
        "width": width,
        "height": height,
        "mae": round(mae, 3),
        "psnr": psnr,
        "diff_pixels": diff_pixels,
        "diff_ratio": round(diff_pixels / total, 5),
        "max_diff": max_diff,
    }, diff_rgb


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def parse_args():
    ap = Parser(description=__doc__, allow_abbrev=False)
    ap.add_argument("original", nargs="?", type=Path)
    ap.add_argument("reborn", nargs="?", type=Path)
    ap.add_argument("--scenario", type=Path, help="ordered JSON list of named PNG pairs")
    ap.add_argument("--diff", type=Path, help="write difference PNG (single pair only)")
    ap.add_argument("--threshold", type=int, default=8, help="RGB tolerance 0..255 (default 8)")
    ap.add_argument("--max-diff-ratio", type=float, default=0.0,
                    help="allowed fraction of differing pixels 0..1 (default 0)")
    ap.add_argument("--crop", help="X,Y,W,H applied to all images")
    args = ap.parse_args()
    if args.scenario:
        if args.original or args.reborn or args.diff:
            ap.error("--scenario excludes positional images and --diff")
    elif not args.original or not args.reborn:
        ap.error("expected ORIGINAL REBORN or --scenario FILE")
    if not 0 <= args.threshold <= 255 or not 0 <= args.max_diff_ratio <= 1:
        ap.error("expected threshold in 0..255 and max-diff-ratio in 0..1")
    if args.crop is not None:
        args.crop = tuple(int(v) for v in args.crop.split(","))
        if len(args.crop) != 4 or min(args.crop[:2]) < 0 or min(args.crop[2:]) <= 0:
            ap.error("expected nonnegative X,Y and positive W,H")
    return args


def scenario_pairs(path):
    steps = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(steps, list) or not steps:
        raise ValueError("expected a nonempty scenario array")
    names = set()
    for step in steps:
        if (not isinstance(step, dict) or set(step) != {"name", "original", "reborn"}
                or not all(isinstance(v, str) and v.strip() for v in step.values())):
            raise ValueError("each step requires name, original and reborn strings")
        if step["name"] in names:
            raise ValueError("duplicate step name")
        names.add(step["name"])
        yield step["name"], path.parent / step["original"], path.parent / step["reborn"]


def run_pair(original, reborn, args):
    w1, h1, rgb1 = read_png(original)
    w2, h2, rgb2 = read_png(reborn)
    if (w1, h1) != (w2, h2):
        return {"status": "fail", "error": "size mismatch",
                "original": [w1, h1], "reborn": [w2, h2]}
    if args.crop:
        w1, h1, rgb1 = crop_rgb(w1, h1, rgb1, args.crop)
        w2, h2, rgb2 = crop_rgb(w2, h2, rgb2, args.crop)
    summary, diff = compare(w1, h1, rgb1, rgb2, args.threshold)
    if args.diff:
        if args.diff.exists() and any(args.diff.samefile(p) for p in (original, reborn)):
            raise ValueError("--diff would overwrite an input")
        write_png(args.diff, w1, h1, diff)
    ratio = summary["diff_pixels"] / (w1 * h1)
    summary["status"] = "pass" if ratio <= args.max_diff_ratio else "fail"
    return summary


def report(args):
    settings = {"threshold": args.threshold, "max_diff_ratio": args.max_diff_ratio,
                "crop": args.crop}
    if not args.scenario:
        return {**settings, **run_pair(args.original, args.reborn, args)}
    results = []
    for name, original, reborn in scenario_pairs(args.scenario):
        try:
            result = run_pair(original, reborn, args)
        except (OSError, ValueError, struct.error, zlib.error) as exc:
            result = {"status": "error", "error": str(exc)}
        results.append({"name": name, **result})
    status = max((r["status"] for r in results), key=EXIT_CODES.get)
    return {**settings, "status": status, "steps": results}


EXIT_CODES = {"pass": 0, "fail": 1, "error": 2}


def main():
    try:
        result = report(parse_args())
    except (OSError, ValueError, struct.error, zlib.error) as exc:
        result = {"status": "error", "error": str(exc)}
    print(json.dumps(result, allow_nan=False, sort_keys=True))
    return EXIT_CODES[result["status"]]


if __name__ == "__main__":
    sys.exit(main())
