#!/usr/bin/env python3
"""Catalogue des fonctions décompilées : une fiche par fonction, requêtes rapides.

Remplace une recherche Ghidra par une recherche dans le dump texte produit par
`DecompBatch.java` (une fonction par bloc `===== nom @ adresse size=N`).
Aucune donnée de jeu n'est écrite dans le dépôt : le dump reste privé et son
chemin se règle par `--dump` ou par la variable `REBORN_DUMP`.

Exemples :
    cases.py --dump ~/tmp/reborn-exports/all.txt --stats
    cases.py --addr 0x5faf64 --show --lines 30
    cases.py --find 0x86                  # qui manipule la valeur 134
    cases.py --str Mainstore_category     # qui cite cette chaîne
    cases.py --called-by 0x5faf64         # qui appelle cette fonction
    cases.py --dossier 0x86               # tout sur un terme, en un appel
    cases.py --tree 0x4cff30 --depth 2    # graphe d'appels autour d'une fonction
    cases.py --grep 0x1148                # texte brut dans les corps décompilés
"""
import argparse
from dataclasses import dataclass, field
import json
import os
from pathlib import Path
import re
import sys

HEADER = re.compile(r"^===== (?P<name>.+?) @ (?P<addr>[\da-fA-F]+) size=(?P<size>\d+)")
CALL = re.compile(r"\bFUN_([\da-fA-F]{8})\b")
CONST = re.compile(r"\b0[xX][\da-fA-F]+\b")
STRING = re.compile(r'"(?:\\.|[^"\\])*"|\bs_[A-Za-z0-9_]+\b')
DEFAULT_DUMP = Path(os.environ.get("REBORN_DUMP", "~/tmp/reborn-exports/all.txt")).expanduser()


@dataclass
class Case:
    name: str
    addr: int
    size: int
    line: int
    calls: set = field(default_factory=set)
    consts: set = field(default_factory=set)
    strings: set = field(default_factory=set)
    body_lines: int = 0

    @property
    def key(self):
        return f"0x{self.addr:08x}"


def value_of(text):
    return int(text, 0)


def scan(lines):
    """Une fiche par fonction, dans l'ordre du dump. Les positions sont celles du dump."""
    current = None
    for index, line in enumerate(lines):
        header = HEADER.match(line)
        if header:
            current = Case(
                name=header["name"].strip(),
                addr=int(header["addr"], 16),
                size=int(header["size"]),
                line=index,
            )
            yield current
            continue
        if current is None:
            continue
        current.body_lines += 1
        for match in CALL.finditer(line):
            target = int(match[1], 16)
            if target != current.addr:  # la signature cite la fonction elle-même
                current.calls.add(target)
        for match in CONST.finditer(line):
            current.consts.add(int(match[0], 16))
        for match in STRING.finditer(line):
            text = match[0]
            current.strings.add(text[1:-1] if text.startswith('"') else text[2:])


def load(path):
    with path.open(encoding="utf-8", errors="replace") as handle:
        return list(scan(handle))


def calls_of(cases, addr):
    for case in cases:
        if case.addr == addr:
            return sorted(case.calls)
    return []


def callers_of(cases, addr):
    return sorted({case.addr for case in cases if addr in case.calls})


def card(cases, addr):
    case = next((c for c in cases if c.addr == addr), None)
    if case is None:
        return None
    return {
        "name": case.name,
        "addr": case.key,
        "size": case.size,
        "line": case.line,
        "body_lines": case.body_lines,
        "calls": [f"0x{c:08x}" for c in sorted(case.calls)],
        "called_by": [f"0x{c:08x}" for c in callers_of(cases, addr)],
        "consts": [hex(c) for c in sorted(case.consts)],
        "strings": sorted(case.strings),
    }


def graph(cases):
    callers = {}
    for case in cases:
        for target in case.calls:
            callers.setdefault(target, set()).add(case.addr)
    return callers


def by_addr(cases):
    return {case.addr: case for case in cases}


def dossier(cases, term):
    """Une seule réponse pour une question « qui touche ce terme ? »."""
    text = term.strip().strip('"')
    kind = "texte"
    entries = []
    if re.fullmatch(r"(?:0[xX])?[\da-fA-F]{1,8}", text) and (text.lower().startswith("0x") or text.isdigit()):
        wanted = value_of(text)
        kind = f"constante {wanted} (0x{wanted:x})"
        entries = [c for c in cases if wanted in c.consts]
    if not entries:
        kind = f"chaîne « {text} »"
        entries = [c for c in cases if any(text in s for s in c.strings)]
    callers = graph(cases)
    return kind, entries, callers


def print_case(case, callers, indent="  "):
    called_by = sorted(callers.get(case.addr, ()))
    print(f"{indent}{case.key} size={case.size:<6} {case.name}  (ligne {case.line})")
    print(f"{indent}  appels={len(case.calls)} appelée={len(called_by)} "
          f"{' '.join(f'0x{c:08x}' for c in called_by[:6])}")
    if case.strings:
        print(f"{indent}  chaînes: " + " | ".join(sorted(case.strings)[:4])[:110])


def tree(cases, addr, depth, limit=12):
    index = by_addr(cases)
    callers = graph(cases)
    seen = set()

    def walk(current, level, prefix):
        if level > depth or current in seen or current not in index:
            return
        seen.add(current)
        case = index[current]
        print(f"{prefix}{case.key} size={case.size} {case.name}")
        if level == depth:
            return
        down = sorted(case.calls)[:limit]
        up = sorted(callers.get(current, ()))[:limit]
        for target in down:
            walk(target, level + 1, prefix + "  ↓ ")
        for target in up:
            walk(target, level + 1, prefix + "  ↑ ")

    walk(addr, 0, "")


def parse_addr(text):
    text = text.strip()
    if text.lower().startswith("0x"):
        return int(text, 16)
    if re.fullmatch(r"[\da-fA-F]{6,8}", text):
        return int(text, 16)
    return int(text, 10)


def show(path, line, count):
    with path.open(encoding="utf-8", errors="replace") as handle:
        for index, text in enumerate(handle):
            if index < line:
                continue
            if index > line + count:
                break
            sys.stdout.write(text)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dump", type=Path, default=DEFAULT_DUMP, help="dump texte des fonctions décompilées")
    parser.add_argument("--addr", help="fiche de la fonction à cette adresse")
    parser.add_argument("--find", help="fonctions qui contiennent cette constante, en hexadécimal ou en décimal")
    parser.add_argument("--str", dest="text", help="fonctions qui citent cette chaîne")
    parser.add_argument("--called-by", help="fonctions qui appellent cette adresse")
    parser.add_argument("--dossier", help="tout sur un terme (constante, fiche, chaîne) en un seul appel")
    parser.add_argument("--tree", help="graphe d'appels autour de cette adresse")
    parser.add_argument("--depth", type=int, default=2, help="profondeur de --tree")
    parser.add_argument("--grep", help="texte brut cherché dans les corps décompilés")
    parser.add_argument("--show", action="store_true", help="afficher le corps décompilé (avec --addr)")
    parser.add_argument("--lines", type=int, default=40, help="lignes affichées par --show")
    parser.add_argument("--limit", type=int, default=40, help="nombre de résultats")
    parser.add_argument("--stats", action="store_true", help="taille du catalogue")
    parser.add_argument("--json", action="store_true", help="sortie JSON")
    args = parser.parse_args()

    if not args.dump.exists():
        parser.error(f"dump introuvable : {args.dump} (voir research/105-dump-fonctions.md)")

    if args.stats:
        cases = load(args.dump)
        calls = sum(len(c.calls) for c in cases)
        total = sum(c.size for c in cases)
        data = {"functions": len(cases), "calls": calls, "code_bytes": total,
                "dump_bytes": args.dump.stat().st_size}
        print(json.dumps(data, indent=2) if args.json else
              f"{len(cases)} fonctions, {calls} appels, {total} octets de code, "
              f"dump de {data['dump_bytes']} octets")
        return 0

    if args.dossier or args.tree or args.grep is not None:
        cases = load(args.dump)
        if args.tree:
            tree(cases, parse_addr(args.tree), args.depth)
            return 0
        if args.grep is not None:
            hits = [c for c in cases if args.grep in c.name]
            print(f"— {len(hits)} fonction(s) dont le nom contient « {args.grep} »")
            for case in hits[: args.limit]:
                print(f"  {case.key} size={case.size:<6} {case.name}")
            if not hits:
                print("  (le nom ne contient pas le texte ; utiliser --find, --str ou --dossier)")
            return 0
        kind, entries, callers = dossier(cases, args.dossier)
        print(f"terme « {args.dossier} » → {kind} : {len(entries)} fonction(s)")
        for case in entries[: args.limit]:
            print_case(case, callers)
        if not entries:
            print("  aucune fonction ne le cite. Vérifier la valeur : une fiche N se lit 0x…")
            return 1
        if args.show and entries:
            print()
            show(args.dump, entries[0].line, args.lines)
        return 0

    if args.addr or args.called_by:
        addr = parse_addr(args.addr or args.called_by)
        cases = load(args.dump)
        if args.called_by:
            found = callers_of(cases, addr)
            print(json.dumps([f"0x{c:08x}" for c in found]) if args.json else
                  "\n".join(f"0x{c:08x} {next(x.name for x in cases if x.addr == c)}" for c in found))
            return 0
        data = card(cases, addr)
        if data is None:
            print(f"aucune fonction à 0x{addr:08x}")
            return 1
        if args.json:
            print(json.dumps(data, indent=2))
        else:
            print(f"{data['name']} @ {data['addr']} size={data['size']} "
                  f"(ligne {data['line']}, {data['body_lines']} lignes)")
            print("  appels   : " + " ".join(data["calls"][:12]))
            print("  appelée  : " + " ".join(data["called_by"][:12]) + (f" … {len(data['called_by'])} au total" if len(data["called_by"]) > 12 else ""))
            print("  chaînes  : " + " ".join(s[:40] for s in data["strings"][:8]))
            print("  constantes: " + " ".join(data["consts"][:16]))
        if args.show:
            print()
            show(args.dump, data["line"], args.lines)
        return 0

    if args.find is None and args.text is None:
        parser.error("choisir --addr, --find, --str, --called-by, --dossier, --tree, --grep ou --stats")

    wanted = value_of(args.find) if args.find is not None else None
    found = []
    for case in load(args.dump):
        if wanted is not None and wanted in case.consts:
            found.append(case)
        elif args.text is not None and any(args.text in s for s in case.strings):
            found.append(case)
        if len(found) >= args.limit * 10:
            break
    if args.json:
        print(json.dumps([{"name": c.name, "addr": c.key, "size": c.size} for c in found], indent=2))
    else:
        for case in found[: args.limit]:
            print(f"{case.key} size={case.size:<7} {case.name}  (ligne {case.line})")
        print(f"— {len(found)} fonction(s), {min(len(found), args.limit)} affichée(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
