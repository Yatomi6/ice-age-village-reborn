#!/usr/bin/env python3
"""Table de correspondance : adresse d'origine ↔ code Rust, note research, test.

Répond en un appel à « où est-ce que cette fonction de l'APK est réimplémentée ? »
au lieu de chercher dans le dépôt puis dans le dump.

    correspondance.py --lookup 0x51ad10
    correspondance.py --stats
    correspondance.py --build        # régénère docs/evidence/correspondance.json
"""
import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent
TABLE = ROOT / "docs" / "evidence" / "correspondance.json"
ADDRESS = re.compile(r"(?<![0-9a-fA-F])(?:0x)?([0-9a-fA-F]{8})(?![0-9a-fA-F])")
FUNCTION = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_]\w*)")
MODULE = re.compile(r"^(?:pub\s+)?mod\s+(\w+)\s*\{")
NOTE = re.compile(r"research/(\d+)")
SKIP = re.compile(r"^(?:0x)?(?:0{4,}|dead|feed|feee|fefe)", re.I)


def scan_rust(path, root):
    """Une entrée par adresse citée, rattachée à la fonction englobante.

    Un commentaire placé juste au-dessus d'une fonction (documentation d'une
    adresse) appartient à cette fonction, pas à la précédente.
    """
    entries = []
    relative = path.relative_to(root).as_posix()
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    functions = []
    for number, line in enumerate(lines, 1):
        found = FUNCTION.match(line)
        if found:
            functions.append((number, found.group(1)))

    def owner(number):
        after = [f for f in functions if number <= f[0] <= number + 3]
        if after:
            return after[0]
        before = [f for f in functions if f[0] <= number]
        return before[-1] if before else None

    for number, line in enumerate(lines, 1):
        for found in ADDRESS.finditer(line):
            address = found.group(1).lower()
            if SKIP.match(address):
                continue
            item = owner(number)
            note = NOTE.search(line)
            entries.append({
                "addr": f"0x{address}",
                "rust": f"{relative}::{item[1]}" if item else relative,
                "ligne": item[0] if item else number,
                "note": f"research/{note.group(1)}" if note else None,
                "source": "code",
            })
    return entries


def scan_notes(root):
    entries = []
    for path in sorted((root / "research").glob("*.md")):
        number = path.name.split("-")[0]
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            for found in ADDRESS.finditer(line):
                address = found.group(1).lower()
                if SKIP.match(address):
                    continue
                entries.append({
                    "addr": f"0x{address}",
                    "rust": None,
                    "note": f"research/{number}",
                    "source": "note",
                })
    return entries


def build(root):
    table = {}
    for path in sorted((root / "crates").rglob("*.rs")):
        for entry in scan_rust(path, root):
            current = table.setdefault(entry["addr"], {"rust": [], "notes": [], "lignes": []})
            if entry["rust"] not in current["rust"]:
                current["rust"].append(entry["rust"])
                current["lignes"].append(entry["ligne"])
            if entry["note"] and entry["note"] not in current["notes"]:
                current["notes"].append(entry["note"])
    for entry in scan_notes(root):
        current = table.setdefault(entry["addr"], {"rust": [], "notes": [], "lignes": []})
        if entry["note"] not in current["notes"]:
            current["notes"].append(entry["note"])
    for value in table.values():
        value["statut"] = "réimplémenté" if value["rust"] else "note seulement"
    return table


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--lookup", help="adresse à chercher (0x0051ad10 ou 51ad10)")
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--stats", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    if args.build:
        table = build(ROOT)
        TABLE.write_text(json.dumps(table, indent=1, sort_keys=True, ensure_ascii=False), encoding="utf-8")
        print(f"{len(table)} adresses dans {TABLE.relative_to(ROOT)}")
        return 0

    if not TABLE.exists():
        parser.error("table absente : lancer --build")

    table = json.loads(TABLE.read_text(encoding="utf-8"))
    if args.stats:
        done = sum(1 for v in table.values() if v["rust"])
        print(f"{len(table)} adresses · {done} réimplémentées · {len(table) - done} en note seule")
        return 0

    if not args.lookup:
        parser.error("choisir --lookup, --stats ou --build")
    key = args.lookup.lower().removeprefix("0x")
    key = "0x" + key.rjust(8, "0")
    entry = table.get(key)
    if entry is None:
        print(json.dumps({"addr": key, "statut": "inconnue"}) if args.json else
              f"{key} · inconnue (ni dans le code, ni dans research/)")
        return 1
    if args.json:
        print(json.dumps({"addr": key, **entry}, ensure_ascii=False))
        return 0
    print(f"{key} · {entry['statut']}")
    for path in entry["rust"]:
        print(f"  rust : {path}")
    for note in entry["notes"]:
        print(f"  note : {note}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
