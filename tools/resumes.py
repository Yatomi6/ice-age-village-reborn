#!/usr/bin/env python3
"""Résumés en une ligne des fonctions du jeu : préparation en lots, fusion, requête.

Le dump texte reste privé (`~/tmp/reborn-exports/all.txt`). Ce script découpe
les fonctions du jeu en lots lisibles par un modèle, fusionne les résumés
produits et permet de les interroger en français.

    resumes.py --prepare --size 40          # écrit les lots + manifeste
    resumes.py --merge                      # assemble resumes.json
    resumes.py --query prix                 # cherche dans les résumés
    resumes.py --stats

Un résumé est une piste, jamais une preuve : la branche décompilée et la
vérification restent obligatoires (AGENTS.md, règle d'or).
"""
import argparse
import json
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cases import DEFAULT_DUMP, load  # noqa: E402

EXPORTS = DEFAULT_DUMP.parent
BATCHES = EXPORTS / "batches"
RESUMES = EXPORTS / "resumes"
GAME_PREFIX = "FUN_"


def read_bodies(dump):
    """Corps décompilés par adresse, coupés au dernier bloc."""
    bodies = {}
    current = None
    lines = []
    with dump.open(encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if line.startswith("===== "):
                if current is not None:
                    bodies[current] = "".join(lines)
                current = int(line.split(" @ ")[1].split(" ")[0], 16)
                lines = []
            elif current is not None:
                lines.append(line)
    if current is not None:
        bodies[current] = "".join(lines)
    return bodies


def select(cases, min_size, max_functions):
    """Fonctions du jeu : non nommées par Ghidra et assez grosses pour compter."""
    chosen = [c for c in cases if c.name.startswith(GAME_PREFIX) and c.size >= min_size]
    chosen.sort(key=lambda c: c.addr)
    return chosen[:max_functions] if max_functions else chosen


def prepare(dump, size, min_size, max_functions, lines, addrs=None, tag=""):
    cases = select(load(dump), min_size, max_functions)
    if addrs:
        known = {c.key for c in cases} | {c.key for c in load(dump)}
        wanted = set(addrs)
        cases = [c for c in load(dump) if c.key in wanted]
    prefix = f"lot{tag}-" if tag else "lot-"
    bodies = read_bodies(dump)
    BATCHES.mkdir(parents=True, exist_ok=True)
    manifest = []
    for index in range(0, len(cases), size):
        chunk = cases[index : index + size]
        name = f"{prefix}{index // size:03d}"
        out = [f"# {name} — {len(chunk)} fonctions du jeu\n"]
        for case in chunk:
            body = bodies.get(case.addr, "").splitlines()
            out.append(f"\n===== {case.name} @ {case.key} size={case.size}\n")
            out.append("\n".join(body[:lines]) + "\n")
            if len(body) > lines:
                out.append(f"… {len(body) - lines} lignes non montrées\n")
        (BATCHES / f"{name}.txt").write_text("".join(out), encoding="utf-8")
        manifest.append({"lot": name, "functions": [c.key for c in chunk]})
    manifest_path = BATCHES / ("manifest{}.json".format(tag and tag))
    manifest_path.write_text(json.dumps(manifest, indent=1), encoding="utf-8")
    return cases, manifest


def merge():
    """Assemble les résumés rendus : un objet JSON par lot dans resumes/."""
    RESUMES.mkdir(parents=True, exist_ok=True)
    merged = {}
    for path in sorted(RESUMES.glob("*.json")):
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            print(f"lot ignoré (JSON invalide) : {path.name}", file=sys.stderr)
            continue
        for entry in data if isinstance(data, list) else data.get("resumes", []):
            if "addr" in entry and "resume" in entry:
                merged[entry["addr"]] = entry["resume"]
    out = EXPORTS / "resumes.json"
    out.write_text(json.dumps(merged, ensure_ascii=False, indent=1), encoding="utf-8")
    return merged, out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dump", type=Path, default=DEFAULT_DUMP)
    parser.add_argument("--size", type=int, default=40, help="fonctions par lot")
    parser.add_argument("--min-size", type=int, default=200, help="taille minimale en octets")
    parser.add_argument("--max-functions", type=int, default=0, help="borne le nombre de fonctions (0 : toutes)")
    parser.add_argument("--lines", type=int, default=80, help="lignes de C montrées par fonction")
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--merge", action="store_true")
    parser.add_argument("--query")
    parser.add_argument("--addrs", help="fichier d'adresses séparées par des espaces ou des retours")
    parser.add_argument("--tag", default="", help="suffixe des noms de lots (2e passe) ")
    parser.add_argument("--stats", action="store_true")
    args = parser.parse_args()

    if not args.dump.exists():
        parser.error(f"dump introuvable : {args.dump} (voir research/105-dump-fonctions.md)")

    if args.prepare:
        addrs = Path(args.addrs).read_text().split() if args.addrs else None
        cases, manifest = prepare(args.dump, args.size, args.min_size, args.max_functions,
                                  args.lines, addrs, args.tag)
        print(f"{len(cases)} fonctions du jeu réparties en {len(manifest)} lots dans {BATCHES}")
        print("Consigne de résumé : docs/prompts/resume-fonctions.md")
        return 0

    if args.merge:
        merged, out = merge()
        print(f"{len(merged)} résumés fusionnés dans {out}")
        return 0

    if args.stats or args.query:
        out = EXPORTS / "resumes.json"
        merged = json.loads(out.read_text(encoding="utf-8")) if out.exists() else {}
        if args.stats:
            print(f"{len(merged)} fonctions résumées ({out})")
            return 0
        needle = args.query.lower()
        hits = [(addr, text) for addr, text in merged.items() if needle in text.lower()]
        for addr, text in sorted(hits)[:40]:
            print(f"{addr}  {text}")
        print(f"— {len(hits)} résumé(s) contiennent « {args.query} »"
              + ("" if merged else " (aucun résumé : lancer --prepare puis la passe de résumé)"))
        return 0

    parser.error("choisir --prepare, --merge, --query ou --stats")
    return 2


if __name__ == "__main__":
    sys.exit(main())
