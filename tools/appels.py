#!/usr/bin/env python3
"""Qui appelle une fonction, avec quels arguments, par quel chemin direct ?"""
import argparse
from collections import defaultdict, deque
from dataclasses import dataclass
import json
import re
from pathlib import Path

from ghidra_c import Body, canonical, corpus


@dataclass
class Call:
    body: Body
    pos: int
    target: str
    args: list

    def record(self, known):
        return dict(source=self.body.name, target=self.target, args=self.args,
                    available=self.target in known, **self.body.place(self.pos))


class Graph:
    def __init__(self, bodies):
        bodies = list(bodies)
        self.known = {b.name for b in bodies}
        self.by_name = defaultdict(set)
        self.out = defaultdict(list)
        self.into = defaultdict(list)
        for b in bodies:
            self.by_name[b.symbol].add(b.name)
        for b in bodies:
            for pos, symbol, args in b.calls():
                names = self.by_name.get(symbol, set())
                if len(names) > 1:
                    continue
                target = self.resolve(symbol)
                call = Call(b, pos, target, args)
                self.out[b.name].append(call)
                self.into[target].append(call)

    def resolve(self, symbol):
        names = self.by_name.get(symbol, set())
        if len(names) > 1:
            raise ValueError(f"{symbol} ambigu, préciser une adresse parmi {sorted(names)}")
        return next(iter(names)) if names else canonical(symbol)

    def origins(self, target, expr, limit, visited=()):
        """Déplier seulement les paramètres transmis tels quels, sans exécuter le C."""
        param = re.fullmatch(r"param_([1-9]\d*)", expr)
        if not param:
            return []
        index = int(param[1]) - 1
        if not limit or (target, index) in visited:
            return []
        result = []
        for call in self.into[target]:
            value = call.args[index] if index < len(call.args) else None
            row = dict(function=call.body.name, arg=index+1, value=value,
                       **call.body.place(call.pos))
            row["origins"] = self.origins(call.body.name, value or "", limit-1,
                                          visited + ((target, index),))
            result.append(row)
        return result

    def route(self, start, end):
        queue = deque([start])
        prev = {start: None}
        while queue:
            node = queue.popleft()
            if node == end:
                path = []
                while prev[node] is not None:
                    path.append(prev[node])
                    node = prev[node].body.name
                return path[::-1]
            for call in self.out[node]:
                if call.target not in prev:
                    prev[call.target] = call
                    queue.append(call.target)
        return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path, help="fichier ou dossier local")
    parser.add_argument("fonction", help="0x…, FUN_…, nom, arm_… ou slice_…")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--depuis", help="plus court chemin statique depuis cette fonction")
    mode.add_argument("--sortants", action="store_true", help="appels émis au lieu des appels reçus")
    mode.add_argument("--manquants", action="store_true", help="cibles directes sans corps exporté")
    parser.add_argument("--arg", type=int, help="afficher uniquement cet argument, numéroté depuis 1")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.arg is not None and args.arg < 1:
        parser.error("--arg commence à 1")
    try:
        g = Graph(corpus([args.exports]))
        dest = g.resolve(args.fonction)
        if args.depuis:
            start = g.resolve(args.depuis)
            calls = g.route(start, dest)
            if calls is None or start not in g.known:
                print("[]" if args.json else "Aucun chemin direct établi dans ces exports.")
                return 1
        elif args.sortants or args.manquants:
            calls = [c for c in g.out[dest] if not args.manquants or c.target not in g.known]
        else:
            calls = g.into[dest]
    except (OSError, ValueError) as err:
        parser.error(str(err))
    records = [c.record(g.known) for c in calls]
    if args.arg:
        for row in records:
            values = row.pop("args")
            row["arg"] = args.arg
            row["value"] = values[args.arg-1] if args.arg <= len(values) else None
    if args.json:
        print(json.dumps(records, ensure_ascii=False))
    elif not records:
        if args.depuis:
            print("Départ et arrivée identiques.")
        elif dest not in g.known:
            print("Aucun corps exporté et aucun résultat pour cette requête.")
        else:
            print("Aucun appel correspondant dans les exports.")
    else:
        for row in records:
            suffix = "" if row["available"] else " [corps absent]"
            detail = (f"arg {args.arg} = {row['value'] or 'absent'}" if args.arg
                      else "(" + ", ".join(row["args"]) + ")")
            print(f"{row['source']} → {row['target']} {detail}{suffix}\n"
                  f"  {row['file']}:{row['line']}  {row['branch']}")
    return 0 if records or args.depuis else 1


if __name__ == "__main__":
    raise SystemExit(main())
