#!/usr/bin/env python3
"""Où un champ est-il écrit, comparé, lu ou transmis par adresse ?"""
import argparse
import json
from pathlib import Path
import re

from appels import Graph
from ghidra_c import canonical, compact, corpus
from loupe import number

# Formes explicites du C produit par Ghidra. Ne pas assimiler un décalage
# d'indice de tableau à un déplacement en octets.
ACCESS = re.compile(
    r"(?P<deref>\*\s*\(\s*(?P<type>(?:\w+\s+)*\w+\s*\*+)\s*\)\s*\(\s*)?"
    r"\b(?P<base>[A-Za-z_]\w*)\s*\+\s*(?P<offset>0[xX][\da-fA-F]+|\d+)[uUlL]*\b"
    r"(?(deref)\s*\))"
)
OP = re.compile(r"\s*(==|!=|<=|>=|<<=|>>=|[-+*/%|&^]=|=(?!=)|\+\+|--|<(?!<)|>(?!>))")
WRITES = {"=", "+=", "-=", "*=", "/=", "%=", "|=", "&=", "^=", "<<=", ">>=", "++", "--"}


def operand(text, comparison=False):
    depth = 0
    for i, c in enumerate(text):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                return compact(text[:i])
            depth -= 1
        elif not depth and (c in ";," or (comparison and text.startswith(("&&", "||"), i))):
            return compact(text[:i])
    return compact(text)


def local_sources(body, expr, before, depth):
    """Affectations textuelles antérieures, sans hypothèse sur le flot de contrôle."""
    if not depth or not re.fullmatch(r"[A-Za-z_]\w*", expr):
        return []
    rows = []
    pattern = re.compile(r"(?<![.>\w*])" + re.escape(expr) + r"\s*=(?!=)")
    for match in pattern.finditer(body.code, 0, before):
        rhs = operand(body.code[match.end():])
        rows.append(dict(function=body.name, local=expr, value=rhs,
                         origins=local_sources(body, rhs, match.start(), depth-1),
                         **body.place(match.start())))
    return rows


def accesses(body, offset, depth=0):
    for m in ACCESS.finditer(body.code):
        if number(m["offset"]) != offset:
            continue
        op = OP.match(body.code, m.end())
        operator, value = "", ""
        if not m["deref"]:
            kind = "adresse"
        elif not op:
            kind = "lecture"
        else:
            operator = op[1]
            kind = "écriture" if operator in WRITES else "comparaison"
            if operator not in ("++", "--"):
                value = operand(body.code[op.end():], kind == "comparaison")
        row = dict(function=body.name, base=m["base"], offset=hex(offset),
                   cast=compact(m["type"] or ""), kind=kind, op=operator, value=value,
                   **body.place(m.start("base")))
        if depth and operator == "=":
            row["origins"] = local_sources(body, value, m.start(), depth)
        yield row


def matches_value(row, wanted):
    """Retenir les chemins avec cette constante littérale, sans évaluer d'expressions."""
    value = row.get("value") or ""
    if re.fullmatch(r"(?:0[xX][\da-fA-F]+|\d+)[uUlL]*", value):
        return number(value.rstrip("uUlL")) == wanted
    row["origins"] = [r for r in row.get("origins", []) if matches_value(r, wanted)]
    return bool(row["origins"])


def show_origins(rows, indent="    "):
    for r in rows:
        label = f"affectation candidate de {r['local']}" if "local" in r else f"arg {r['arg']}"
        print(f"{indent}← {r['function']}  {label} = {r['value'] or 'absent'}"
              f"  {r['file']}:{r['line']}  {r['branch']}")
        show_origins(r["origins"], indent + "  ")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path)
    parser.add_argument("offset", type=number, help="entier décimal ou hexadécimal avec 0x")
    parser.add_argument("--fonction", help="adresse 0x…, nom ou fragment")
    parser.add_argument("--base", help="identifiant de base exact dans le C")
    parser.add_argument("--ecritures", action="store_true")
    parser.add_argument("--valeur", type=number, help="affectations simples de cet entier, y compris via un argument")
    parser.add_argument("--origines", type=int, choices=range(6),
                        help="remonter N niveaux de paramètres ou de variables locales")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.origines is None:
        args.origines = 1 if args.valeur is not None else 0
    rows = []
    try:
        bodies = list(corpus([args.exports]))
        graph = Graph(bodies) if args.origines else None
        for body in bodies:
            if args.fonction and canonical(args.fonction) not in (body.name, body.symbol):
                continue
            for row in accesses(body, args.offset, args.origines):
                if args.base and args.base != row["base"]:
                    continue
                if not args.ecritures or row["kind"] == "écriture":
                    if graph and row["op"] == "=" and not row["origins"]:
                        row["origins"] = graph.origins(body.name, row["value"], args.origines)
                    if args.valeur is None or (row["op"] == "=" and matches_value(row, args.valeur)):
                        rows.append(row)
    except OSError as err:
        parser.error(str(err))
    rows.sort(key=lambda r: (r["kind"] != "écriture", r["function"], r["line"]))
    if args.json:
        print(json.dumps(rows, ensure_ascii=False))
    elif not rows:
        print("Aucun accès correspondant reconnu dans les exports.")
    else:
        for r in rows:
            field = f"{r['base']} + {r['offset']}"
            if r["cast"]:
                field = f"*({r['cast']})({field})"
            print(f"{r['kind']}  {r['function']}  {field} {r['op']} {r['value']}".rstrip())
            print(f"  {r['file']}:{r['line']}  {r['branch']}")
            show_origins(r.get("origins", []))
    return 0 if rows else 1


if __name__ == "__main__":
    raise SystemExit(main())
