#!/usr/bin/env python3
"""Extracteur des archives DLC `IADLC-*.zip` (et `IADLC.zip`) d'Ice Age Village.

Malgré l'extension `.zip`, ces fichiers ne sont pas des archives ZIP : c'est le
conteneur « GameContent » du CDN Gameloft (format décodé dans
`research/238-dlc-gamecontent.md`).

Structure :

1. **En-tête** : suite d'enregistrements `GameContent` (chacun : compteurs
   u32, chaîne UTF-16LE préfixée par `0x0020`, bourrage MSVC `cd cd…`/`fd fd…`,
   puis signature `a1 d9 53 51 00 00 00 8c` suivie de **deux u64** : l'offset de
   début et l'offset de fin du blob).
2. **Blobs** : chaque intervalle `[début, fin[` est un flux **zlib** unique
   (`78 9c …`) qui se décompresse en un « blob » (indexé, sans nom).
3. **Blob** : en-tête de métadonnées (quelques centaines d'octets, non décodé)
   suivi de **flux LZMA « alone »** précédés d'un octet de drapeaux `0x7f`
   (même convention que les archives AuroraX, cf. `research/02-assets-formats.md`).

Usage :

    python3 tools/iadlc_extract.py --input ~/Downloads/IADLC-1811617.zip \
        --output ~/iav-cache-cdn/dlc

    python3 tools/iadlc_extract.py --input ~/Downloads --pattern 'IADLC*.zip' \
        --output ~/iav-cache-cdn/dlc --index ~/iav-cache-cdn/dlc-index.json

Le script n'écrit que des données locales ; il ne produit aucun fichier dans le
dépôt. Les fichiers extraits portent le nom `<sha256[:16]>.bin` et sont
dédupliqués entre archives.
"""

from __future__ import annotations

import argparse
import glob
import hashlib
import json
import lzma
import os
import struct
import sys
import zlib

# Signature des enregistrements « GameContent » (voir research/238-dlc-gamecontent.md).
RECORD_SIG = bytes.fromhex("a1d95351 0000008c")

# Début d'un flux LZMA « alone » précédé de l'octet de drapeaux 0x7f.
STREAM_SIG = b"\x7f\x5d\x00\x00"


def iter_blob_ranges(data: bytes) -> list[tuple[int, int]]:
    """Retourne les intervalles `[début, fin[` des blobs zlib du conteneur."""
    ranges: list[tuple[int, int]] = []
    pos = 0
    while True:
        i = data.find(RECORD_SIG, pos)
        if i < 0:
            break
        pos = i + 1
        if i + len(RECORD_SIG) + 16 > len(data):
            break
        start, end = struct.unpack_from("<QQ", data, i + len(RECORD_SIG))
        if 0 < start < end <= len(data):
            ranges.append((start, end))
    # Les plages peuvent être trouvées dans le désordre ; on les trie et on
    # supprime les doublons exacts.
    seen: set[tuple[int, int]] = set()
    out: list[tuple[int, int]] = []
    for r in sorted(ranges):
        if r not in seen:
            seen.add(r)
            out.append(r)
    return out


def inflate_blobs(data: bytes) -> list[tuple[int, int, bytes]]:
    """Décompresse chaque blob zlib ; retourne `(début, fin, blob)`.

    Certaines archives (les petites, de type « patch ») n'ont pas de blobs zlib :
    les flux LZMA y sont écrits directement. On retombe alors sur le fichier
    entier comme blob unique.
    """
    blobs: list[tuple[int, int, bytes]] = []
    for start, end in iter_blob_ranges(data):
        dec = zlib.decompressobj()
        try:
            blob = dec.decompress(data[start:end])
        except zlib.error:
            continue
        if not dec.eof:
            continue
        blobs.append((start, end, blob))
    if not blobs:
        blobs.append((0, len(data), data))
    return blobs


def iter_lzma_streams(blob: bytes):
    """Itère les flux LZMA « alone » d'un blob.

    Chaque flux est précédé de l'octet `0x7f` ; la taille décompressée est
    déclarée dans l'en-tête LZMA et sert de contrôle d'intégrité (les
    occurrences fortuites de la signature sont écartées).
    """
    pos = 0
    while True:
        i = blob.find(STREAM_SIG, pos)
        if i < 0:
            return
        pos = i + 1
        # i pointe sur l'octet de drapeaux 0x7f ; le flux LZMA « alone » commence
        # juste après : propriétés 0x5d (i+1), dictionnaire u32 (i+2..i+5),
        # taille décompressée u64 (i+6..i+13).
        declared = struct.unpack_from("<Q", blob, i + 6)[0]
        if declared == 0 or declared > 1 << 30:
            continue
        dec = lzma.LZMADecompressor(format=lzma.FORMAT_ALONE)
        try:
            payload = dec.decompress(blob[i + 1 :])
        except lzma.LZMAError:
            continue
        if len(payload) != declared:
            continue
        consumed = len(blob) - (i + 1) - len(dec.unused_data)
        yield i, i + 1 + consumed, payload
        pos = i + 1 + consumed


def magic_kind(payload: bytes) -> str:
    """Classe grossièrement un payload d'après ses premiers octets."""
    if payload.startswith(b"\xdf\x05"):
        return "bsprite"
    if len(payload) >= 6 and payload[0] == 0x7F:
        return "lzma"
    if payload.startswith(b"PK\x03\x04"):
        return "zip"
    if payload.startswith(b"\x5d\x00\x00"):
        return "lzma-raw"
    if payload[:4] == b"\x00\x00\x00\x00":
        return "zero"
    printable = sum(1 for b in payload[:64] if 32 <= b < 127)
    if printable > 48:
        return "text"
    return "bin"


def extract(path: str, out_dir: str, index: dict, keep_blobs: bool) -> None:
    data = open(path, "rb").read()
    name = os.path.basename(path)
    blobs = inflate_blobs(data)
    entry = {
        "file": name,
        "size": len(data),
        "blobs": [],
        "streams": [],
    }
    for bi, (start, end, blob) in enumerate(blobs):
        entry["blobs"].append({"start": start, "end": end, "uncompressed": len(blob)})
        if keep_blobs:
            bpath = os.path.join(out_dir, "blobs", f"{name}.blob{bi}.bin")
            os.makedirs(os.path.dirname(bpath), exist_ok=True)
            with open(bpath, "wb") as fh:
                fh.write(blob)
        for si, (s0, s1, payload) in enumerate(iter_lzma_streams(blob)):
            digest = hashlib.sha256(payload).hexdigest()
            kind = magic_kind(payload)
            entry["streams"].append(
                {
                    "blob": bi,
                    "index": si,
                    "offset": s0,
                    "compressed": s1 - s0,
                    "size": len(payload),
                    "sha256": digest,
                    "kind": kind,
                }
            )
            if digest not in index["blobs"]:
                out = os.path.join(out_dir, digest[:16] + ".bin")
                os.makedirs(out_dir, exist_ok=True)
                with open(out, "wb") as fh:
                    fh.write(payload)
                index["blobs"][digest] = {
                    "path": out,
                    "size": len(payload),
                    "kind": kind,
                    "sources": [],
                }
            src = index["blobs"][digest]["sources"]
            if name not in src:
                src.append(name)
    index.setdefault("archives", {})[name] = entry


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True, help="fichier IADLC ou dossier")
    ap.add_argument("--pattern", default="IADLC*.zip", help="motif si --input est un dossier")
    ap.add_argument("--output", default=".", help="dossier de sortie (hors dépôt)")
    ap.add_argument("--index", help="index JSON cumulatif (défaut: <output>/index.json)")
    ap.add_argument("--keep-blobs", action="store_true", help="conserve aussi les blobs décompressés")
    ap.add_argument("--list", action="store_true", help="n'extrait rien, affiche la structure")
    ap.add_argument("--verbose", action="store_true", help="détaille chaque flux extrait")
    args = ap.parse_args(argv)

    index_path = args.index or os.path.join(args.output, "index.json")
    index: dict = {"blobs": {}, "archives": {}}
    if os.path.exists(index_path):
        try:
            index = json.load(open(index_path))
        except json.JSONDecodeError:
            pass
    index.setdefault("blobs", {})
    index.setdefault("archives", {})

    if os.path.isdir(args.input):
        files = sorted(glob.glob(os.path.join(args.input, args.pattern)))
    else:
        files = [args.input]

    for path in files:
        if args.list:
            data = open(path, "rb").read()
            blobs = inflate_blobs(data)
            print(
                f"{os.path.basename(path)}: {len(data)} o, "
                f"{len(blobs)} blob(s) zlib, "
                f"{sum(1 for _, _, b in blobs for _ in iter_lzma_streams(b))} flux LZMA"
            )
            continue
        extract(path, args.output, index, args.keep_blobs)
        print(f"{os.path.basename(path)}: extrait")

    if not args.list:
        os.makedirs(os.path.dirname(index_path), exist_ok=True)
        with open(index_path, "w") as fh:
            json.dump(index, fh, indent=1)
        print(f"index: {index_path} ({len(index['blobs'])} blobs uniques)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
