"""Lecture locale des exports DecompAt, DecompXrefs, UiArmDecomp et UiSlice."""
from bisect import bisect_right
from dataclasses import dataclass
from functools import cached_property
from pathlib import Path
import re

from loupe import MASK, branch_text, scan

HEADER = re.compile(r"^(?:={5,}|#{5,})[ \t]+(.+)$", re.M)
NAME = re.compile(r"(?P<name>\S+)\s+@\s+(?P<addr>[\da-fA-F]+)\b")
BLOCK = re.compile(r"(arm|slice) (?:0x)?([\da-fA-F]+)\b")
ADDRESS = re.compile(r"(?:FUN_|fn_|0x)([\da-fA-F]+)$", re.I)
CALL = re.compile(r"\b([A-Za-z_]\w*)\s*\(")


def canonical(name):
    match = ADDRESS.fullmatch(name)
    return f"0x{int(match[1], 16):08x}" if match else name


def compact(text):
    return " ".join(text.split())


def pair(text, pos):
    depth = 1
    end = {"(": ")", "{": "}"}[text[pos]]
    for i in range(pos + 1, len(text)):
        if text[i] == end:
            depth -= 1
            if depth == 0:
                return i
        elif text[i] == text[pos]:
            depth += 1
    return None


def arguments(text):
    start = depth = 0
    args = []
    for i, c in enumerate(text):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "," and not depth:
            args.append(compact(text[start:i]))
            start = i + 1
    if text.strip() or args:
        args.append(compact(text[start:]))
    return args


@dataclass
class Body:
    name: str
    symbol: str
    path: Path
    first: int
    code: str

    @cached_property
    def breaks(self):
        return [i for i, c in enumerate(self.code) if c == "\n"]

    @cached_property
    def cases(self):
        # Conserver uniquement les lignes non ambiguës.
        rows = {}
        for row in scan(self.code):
            rows.setdefault(row["line"], set()).add(branch_text(row["branches"]))
        return rows

    def place(self, pos):
        n = bisect_right(self.breaks, pos)
        cases = self.cases.get(n + 1, set())
        case = next(iter(cases)) if len(cases) == 1 else "portée à vérifier"
        case = re.sub(r"L(\d+)\[", lambda m: f"L{self.first + int(m[1]) - 1}[", case)
        return dict(file=str(self.path), line=self.first + n, branch=case)

    def calls(self):
        for m in CALL.finditer(self.code):
            if m[1] in {"if", "while", "for", "sizeof", "switch", "return", "do", "else", "case"}:
                continue
            end = pair(self.code, m.end() - 1)
            if end is not None:
                yield m.start(), m[1], arguments(self.code[m.end():end])


def bodies(path):
    source = path.read_text(encoding="utf-8", errors="replace")
    # Masquer les littéraux avant d'apparier les délimiteurs. Ne pas exporter de textes.
    def mask(m):
        return re.sub(r"[^\n]", " " if m[0].startswith("/") else "?", m[0])
    source = MASK.sub(mask, source)
    headers = list(HEADER.finditer(source))
    for i, h in enumerate(headers):
        title = h[1]
        match, block = NAME.match(title), BLOCK.match(title)
        if match:
            name, symbol = canonical("0x" + match["addr"]), match["name"]
        elif block:
            name = symbol = f"{block[1]}_{block[2].lower()}"
        else:
            continue
        end = headers[i + 1].start() if i + 1 < len(headers) else len(source)
        section = source[h.end():end]
        brace = re.search(r"\)\s*\{", section)
        if not brace:
            continue
        start = brace.end() - 1
        stop = pair(section, start)
        if stop is not None:
            yield Body(name, symbol, path, source.count("\n", 0, h.end() + start) + 1,
                       section[start:stop+1])


def corpus(paths):
    seen = set()
    for path in paths:
        files = [path]
        if path.is_dir():
            files = sorted(p for p in path.iterdir()
                           if p.suffix in {".log", ".txt", ".c"} and p.is_file())
        for file in files:
            for body in bodies(file):
                key = body.name, body.code
                if key not in seen:
                    seen.add(key)
                    yield body
