#!/usr/bin/env python3
"""Decode the `21_010` profanity word list (plaintext, not XTEA).

Format (little-endian), verified on the full file (60 678 bytes):

    8 bytes   opaque header (hash-like: 94 66 14 bb 08 00 00 00)
    repeated until EOF:
        u16 code_len, code bytes (FR, EN, JP, SP, DE, IT, KR, SC)
        u32 word_count
        word_count × (u16 len, UTF-8 bytes)

Usage: wordlist_extract.py [<21_010.bin>] [<out_dir>]
Defaults: ~/iav-cache/tables/21_010.bin , ~/iav-cache/wordlist
"""
from __future__ import annotations

import struct
import sys
from pathlib import Path


def parse(data: bytes) -> dict[str, list[str]]:
    out: dict[str, list[str]] = {}
    i = 8
    while i < len(data):
        (code_len,) = struct.unpack_from("<H", data, i)
        i += 2
        code = data[i : i + code_len].decode("utf-8")
        i += code_len
        (count,) = struct.unpack_from("<I", data, i)
        i += 4
        words = []
        for _ in range(count):
            (wlen,) = struct.unpack_from("<H", data, i)
            i += 2
            words.append(data[i : i + wlen].decode("utf-8"))
            i += wlen
        out[code] = words
    return out


def main() -> int:
    home = Path.home()
    src = Path(sys.argv[1]) if len(sys.argv) > 1 else home / "iav-cache/tables/21_010.bin"
    dst = Path(sys.argv[2]) if len(sys.argv) > 2 else home / "iav-cache/wordlist"
    data = src.read_bytes()
    langs = parse(data)
    dst.mkdir(parents=True, exist_ok=True)
    total = 0
    for code, words in langs.items():
        (dst / f"{code}.txt").write_text("\n".join(words) + "\n", encoding="utf-8")
        total += len(words)
        print(f"{code}: {len(words)} words")
    print(f"{len(langs)} languages, {total} words -> {dst}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
