#!/usr/bin/env python3
"""Repérer appels, constantes et sauts dans les branches des exports C Ghidra."""
import argparse
from dataclasses import dataclass
import json
from pathlib import Path
import re
import sys


HEADER = re.compile(r"^(?:#{5,}|={5,})\s+(.+)$")
MASK = re.compile(r"""//[^\n]*|/\*.*?(?:\*/|\Z)|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'""", re.S)
TOKEN = re.compile(
    r"\bcase\s+(?P<case>0[xX][\da-fA-F]+|\d+)\s*:|\bdefault\s*:"
    r"|\bgoto\s+(?P<jump>\w+)|^(?:[ \t]*)(?P<label>(?!default\b)[A-Za-z_]\w*)\s*:(?!:)"
    r"|[A-Za-z_]\w*|0[xX][\da-fA-F]+|\d+|[^\s]"
)
CONTROL = {"if", "while", "for", "switch", "return", "sizeof"}


@dataclass
class Switch:
    line: int
    labels: tuple = ()
    fresh: bool = False


def number(value):
    return int(value, 16 if value.lower().startswith("0x") else 10)


def key(value):
    if re.fullmatch(r"0[xX][\da-fA-F]+|\d+", value):
        return hex(number(value))
    return value


def scan(source):
    """Les positions sont lexicales. Un goto ne change jamais la pile de switch."""
    stack = []
    section = "?"
    section_line = 0
    pending = None
    parens = []
    previous = None
    masked = MASK.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), source)
    for line, code in enumerate(masked.split("\n"), 1):
        header = HEADER.match(code)
        if header:
            section = header[1].strip()
            section_line = line
            stack.clear()
            parens.clear()
            previous = None
            pending = None
            continue
        for match in TOKEN.finditer(code):
            token = match[0]
            before, previous = previous, token
            if token == "(":
                parens.append(before if before and before.isidentifier() and before not in CONTROL else None)
            elif token == ")" and parens:
                parens.pop()
            current = next((s for s in reversed(stack) if s is not None), None)
            if match["case"] or re.fullmatch(r"default\s*:", token):
                if current is not None:
                    value = key(match["case"] or "default")
                    current.labels = (current.labels if current.fresh else ()) + (value,)
                    current.fresh = True
                continue
            if current is not None:
                current.fresh = False
            if token == "switch":
                pending = Switch(line)
            elif token == "{":
                stack.append(pending)
                pending = None
            elif token == "}":
                if stack:
                    stack.pop()
                pending = None
            elif token == ";":
                pending = None
            if match["jump"]:
                kind, name = "goto", match["jump"]
            elif match["label"]:
                kind, name = "label", match["label"]
            elif token.isidentifier() and token not in CONTROL and code[match.end():].lstrip().startswith("("):
                kind, name = "appel", token
            elif token.isidentifier() or token[0].isdigit():
                kind, name = "mot", token
            else:
                continue
            branches = [(s.line, s.labels) for s in stack if s is not None and s.labels]
            yield dict(section=section, section_line=section_line, line=line,
                       branches=branches, kind=kind, name=name,
                       caller=next((x for x in reversed(parens) if x), None))


def select(source, case=None, find=None):
    rows = list(scan(source))
    labels = {(r["section_line"], r["name"]): r for r in rows if r["kind"] == "label"}
    for row in rows:
        branches = row["branches"]
        if case is not None and (not branches or key(case) not in branches[-1][1]):
            continue
        if find is not None:
            if key(row["name"]) != key(find):
                continue
        elif row["kind"] == "mot" or (not branches and row["kind"] == "appel"):
            continue
        if row["kind"] == "goto":
            target = labels.get((row["section_line"], row["name"]))
            row["target"] = target["line"] if target else None
            row["target_branches"] = target["branches"] if target else []
        yield row


def branch_text(branches):
    return " > ".join(f"L{line}[{'|'.join(values)}]" for line, values in branches) or "hors case"


def describe(row):
    jump = f" dans {row['caller']}" if row["caller"] else ""
    if "target" in row:
        jump = (f" → L{row['target']} {branch_text(row['target_branches'])}"
                if row["target"] else " → cible absente")
    return (f"{row['file']}:{row['line']}  {row['section']}  "
            f"{branch_text(row['branches'])}  {row['kind']} {row['name']}{jump}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="+", type=Path, help="exports texte, un ou plusieurs")
    parser.add_argument("--case", help="branche la plus interne, décimal, hexadécimal ou default")
    parser.add_argument("--find", help="identifiant ou entier exact, hors chaînes et commentaires")
    parser.add_argument("--json", action="store_true", help="un objet JSON par résultat")
    args = parser.parse_args()
    found = False
    for path in args.files:
        try:
            source = path.read_text(encoding="utf-8")
        except (OSError, UnicodeError) as err:
            parser.error(str(err))
        for row in select(source, args.case, args.find):
            row["file"] = str(path)
            print(json.dumps(row, ensure_ascii=False) if args.json else describe(row))
            found = True
    return 0 if found else 1


if __name__ == "__main__":
    sys.exit(main())
