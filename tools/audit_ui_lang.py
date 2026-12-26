#!/usr/bin/env python3
"""Audit des libellés d'interface du client Reborn (tâche R17).

Scanne les sources Rust du client (`crates/reborn-app/src/*.rs` par défaut),
extrait les littéraux de chaîne et les classe en quatre familles :

- `cle_lang`   : clé `.LANG` (le texte vient du cache local) ;
- `a_localiser`: chaîne affichée codée en dur (texte de repli, gabarit) ;
- `identifiant`: identifiant technique (commande, son, nom de table) ;
- `jeton`      : jeton court ou symbole (`?`, `—`, `+`, `{:.0} %`).

Le classement repose sur le **contexte d'appel** (`label(lang, CLE, repli)`,
`local(CLE)`, `localized(lang, CLE)`, `.unwrap_or("repli")`, `Node::button`)
puis sur la forme du littéral. Aucune liste d'écrans n'est figée : les
regroupements « écran » sont les fonctions englobantes, et tout fichier
`*.rs` présent est lu.

Option `--lang-dir` : croise les clés extraites avec un cache `.LANG` local
(`22.pak_000.bin` EN / `22.pak_001.bin` FR) et signale les clés sans texte.
Aucun cache n'est requis pour les tests (`--root` accepte une arborescence
synthétique).

Sorties : Markdown (`--md`) et/ou JSON (`--json`), sinon stdout.
Les sorties contiennent des libellés du client : ne pas committer les
sorties générées depuis un cache `.LANG` réel.

Usage :
    python3 tools/audit_ui_lang.py [--root DIR] [--lang-dir DIR]
                                   [--md FILE] [--json FILE] [--strict]
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from ui_reborn_labels import (  # noqa: E402
    DEFAULT_EN_BLOB,
    DEFAULT_FR_BLOB,
    DEFAULT_LANG_DIR,
    load_lang,
)

try:  # inventaire R13, optionnel (compare les clés du code à la spécification)
    from ui_reborn_labels import SCREENS as R13_SCREENS  # noqa: E402
except Exception:  # pragma: no cover - dépend d'un fichier voisin
    R13_SCREENS = []

DEFAULT_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SOURCES = "crates/reborn-app/src"

CAT_KEY = "cle_lang"
CAT_TEXT = "a_localiser"
CAT_IDENT = "identifiant"
CAT_TOKEN = "jeton"
CATEGORIES = (CAT_KEY, CAT_TEXT, CAT_IDENT, CAT_TOKEN)

# Appels dont un argument est une clé `.LANG` : (index de la clé, index du repli).
KEY_CALLS: dict[str, tuple[int, int | None]] = {
    "label": (1, 2),
    "local": (0, None),
    "localized": (1, None),
    "draw_localized": (4, None),
    "localized_event_names": (0, None),
}

# Appels dont un argument est un texte de repli codé en dur.
FALLBACK_CALLS: dict[str, int] = {
    "unwrap_or": 0,
    "unwrap_or_else": 0,
}

# Appels qui n'affichent rien à l'écran (journal, diagnostic, test).
LOG_CALLS = {"event", "log", "eprintln", "println", "print", "dbg", "expect", "panic"}
PATH_SHAPE = re.compile(
    r"^(?:[\w.\-]+/)*[\w.\-]+\.(?:bin|png|json|tsv|txt|pak|amz)$"
    r"|^\.[\w\-]*$"
    r"|^(?:\{\w*\}|[\w\-]+)(?:\.(?:p?ak|bin|png|json|tsv|txt)|_\{\w+\}|_)+"
)
PLACEHOLDER = re.compile(r"^(?:%[sdif]|\{[^}]*\}|—|-|\+|\?)$")

# Clé `.LANG` reconnaissable à sa forme (ex. `MessageHUD_Quest`).
KEY_SHAPE = re.compile(r"^[A-Z][A-Za-z0-9]*(?:_[A-Za-z0-9]+)+$")
# Clé `.LANG` sans tiret bas mais en PascalCase composé (ex. `MainOptions`).
KEY_PASCAL = re.compile(r"^[A-Z][a-z0-9]+(?:[A-Z][a-z0-9]+)+$")
IDENT = re.compile(r"^[a-z][a-z0-9_]*$")
SOUND = re.compile(r"^(?:sfx|mus|ui|amb)_[a-z0-9_]+$")
FN_DECL = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)")
MOD_DECL = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*\{")
MATCH_ARM = re.compile(r"=>\s*$")


@dataclass(frozen=True)
class RawLiteral:
    """Littéral de chaîne repéré dans une source Rust."""

    text: str
    line: int
    start: int


@dataclass(frozen=True)
class Literal:
    """Littéral classé, rattaché à son fichier, sa fonction et son appel."""

    path: str
    line: int
    text: str
    function: str
    in_tests: bool
    call: str
    arg_index: int
    category: str
    detail: str = "ui"

    def as_dict(self) -> dict:
        return {
            "path": self.path,
            "line": self.line,
            "function": self.function,
            "in_tests": self.in_tests,
            "call": self.call,
            "arg_index": self.arg_index,
            "text": self.text,
            "category": self.category,
            "detail": self.detail,
        }


def _unescape(char: str) -> str:
    return {
        "n": "\n",
        "t": "\t",
        "r": "\r",
        "0": "\0",
        "\\": "\\",
        '"': '"',
        "'": "'",
    }.get(char, char)


def scan_literals(source: str) -> tuple[list[RawLiteral], str]:
    """Retourne les littéraux de chaîne et un masque sans commentaires ni textes.

    Le masque a la même longueur que la source : commentaires et contenu des
    littéraux sont remplacés par des espaces, ce qui permet d'analyser le
    contexte d'appel sans être trompé par un `(` ou une `,` dans un texte.
    """
    mask = list(source)
    literals: list[RawLiteral] = []
    i = 0
    n = len(source)
    line = 1
    while i < n:
        c = source[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if c == "/" and i + 1 < n and source[i + 1] in "/*":
            if source[i + 1] == "/":
                while i < n and source[i] != "\n":
                    mask[i] = " "
                    i += 1
                continue
            depth = 0
            while i < n:
                if source[i] == "\n":
                    line += 1
                elif source[i : i + 2] == "/*":
                    depth += 1
                    mask[i] = mask[i + 1] = " "
                    i += 2
                    continue
                elif source[i : i + 2] == "*/":
                    depth -= 1
                    mask[i] = mask[i + 1] = " "
                    i += 2
                    if depth == 0:
                        break
                    continue
                mask[i] = " "
                i += 1
            continue
        if c == "'":
            # Littéral de caractère (à masquer) ou durée de vie (à ignorer).
            if i + 1 < n and source[i + 1] == "\\":
                end = min(i + 4, n)
                for k in range(i, end):
                    if source[k] != "\n":
                        mask[k] = " "
                i = end
                continue
            if i + 2 < n and source[i + 2] == "'":
                for k in range(i, i + 3):
                    mask[k] = " "
                i += 3
                continue
            i += 1
            continue
        if c == "r" and i + 1 < n and source[i + 1] in '#"':
            j = i + 1
            hashes = 0
            while j < n and source[j] == "#":
                hashes += 1
                j += 1
            if j < n and source[j] == '"':
                start_line = line
                content_start = j + 1
                closing = '"' + "#" * hashes
                end = source.find(closing, content_start)
                end = n if end == -1 else end
                text = source[content_start:end]
                line += text.count("\n")
                stop = min(end + len(closing), n)
                for k in range(i, stop):
                    if source[k] != "\n":
                        mask[k] = " "
                literals.append(RawLiteral(text, start_line, i))
                i = stop
                continue
        if c == '"':
            start = i
            start_line = line
            i += 1
            buf: list[str] = []
            while i < n and source[i] != '"':
                if source[i] == "\\" and i + 1 < n:
                    buf.append(_unescape(source[i + 1]))
                    i += 2
                    continue
                if source[i] == "\n":
                    line += 1
                buf.append(source[i])
                i += 1
            stop = min(i + 1, n)
            for k in range(start, stop):
                if source[k] != "\n":
                    mask[k] = " "
            literals.append(RawLiteral("".join(buf), start_line, start))
            i = stop
            continue
        i += 1
    return literals, "".join(mask)


def _call_context(mask: str, start: int) -> tuple[str, int]:
    """Nom de l'appel englobant le littéral et index de son argument."""
    depth = 0
    i = start - 1
    while i >= 0:
        c = mask[i]
        if c in ")]}":
            depth += 1
        elif c in "([{":
            if depth:
                depth -= 1
            elif c == "(":
                commas = 0
                inner = 0
                for k in range(i + 1, start):
                    ck = mask[k]
                    if ck in "([{":
                        inner += 1
                    elif ck in ")]}":
                        inner -= 1
                    elif ck == "," and inner == 0:
                        commas += 1
                j = i - 1
                while j >= 0 and mask[j] in " \t\n\r":
                    j -= 1
                if j >= 0 and mask[j] == "!":
                    j -= 1
                k = j
                while k >= 0 and (mask[k].isalnum() or mask[k] in "_:"):
                    k -= 1
                return mask[k + 1 : j + 1].strip(), commas
            else:
                return "", -1
        i -= 1
    return "", -1


def _enclosing_opener(mask: str, start: int) -> str:
    """Caractère de la parenthèse ouvrante qui contient le littéral."""
    depth = 0
    i = start - 1
    while i >= 0:
        c = mask[i]
        if c in ")]}":
            depth += 1
        elif c in "([{":
            if depth:
                depth -= 1
            else:
                return c
        i -= 1
    return ""


def _arm_value(mask: str, start: int) -> bool:
    """Vrai si le littéral est la valeur d'une branche `match ... =>`."""
    i = start - 1
    while i >= 0 and mask[i] not in "\n;,{}()[]":
        i -= 1
    return mask[i + 1 : start].strip().endswith("=>")


def _declarations(source: str) -> list[tuple[int, str, str, bool]]:
    """Déclarations de premier niveau : `(ligne, genre, nom, module_de_test)`."""
    found: list[tuple[int, str, str, bool]] = []
    previous = ""
    for number, text in enumerate(source.splitlines(), start=1):
        if not text.strip():
            continue
        annotated = previous.strip() == "#[cfg(test)]"
        previous = text
        match = FN_DECL.match(text)
        if match:
            found.append((number, "fn", match.group(1), False))
            continue
        match = MOD_DECL.match(text)
        if match:
            found.append((number, "mod", match.group(1), annotated))
    return found


def _scope_at(decls: list[tuple[int, str, str, bool]], line: int) -> tuple[str, bool]:
    """Fonction englobante et appartenance à un module de tests."""
    function = "<module>"
    in_tests = False
    for decl_line, kind, name, is_test in decls:
        if decl_line > line:
            break
        if kind == "fn":
            function = name
        else:
            in_tests = is_test
    return function, in_tests


def classify(
    text: str,
    call: str,
    arg_index: int,
    opener: str = "",
    arm_value: bool = False,
) -> str:
    """Classe un littéral d'après son contexte d'appel puis sa forme."""
    key_slot = KEY_CALLS.get(call)
    if key_slot and arg_index == key_slot[0]:
        return CAT_KEY
    fallback_slot = KEY_CALLS.get(call, (None, None))[1]
    if fallback_slot is not None and arg_index == fallback_slot:
        return CAT_TEXT
    if call in FALLBACK_CALLS and arg_index == FALLBACK_CALLS[call]:
        return CAT_TEXT
    if SOUND.fullmatch(text):
        return CAT_IDENT
    if PLACEHOLDER.fullmatch(text) or not any(char.isalpha() for char in text):
        return CAT_TOKEN
    if KEY_SHAPE.fullmatch(text):
        # Une constante en majuscules (`DINO_WORLD`) n'est pas une clé.
        return CAT_KEY if any(char.islower() for char in text) else CAT_IDENT
    if IDENT.fullmatch(text):
        return CAT_IDENT
    if KEY_PASCAL.fullmatch(text):
        # PascalCase composé : clé dans une branche `match` ou un tableau
        # de libellés, identifiant technique ailleurs (`IceAgeBreeding`).
        return CAT_KEY if (arm_value or opener == "[") else CAT_IDENT
    return CAT_TEXT


def detail_of(text: str, call: str) -> str:
    """Sous-classe d'une chaîne codée en dur : `ui`, `journal` ou `chemin`."""
    if call in LOG_CALLS:
        return "journal"
    if PATH_SHAPE.fullmatch(text) or ("/" in text and " " not in text):
        return "chemin"
    return "ui"


def extract_file(path: Path, relative: str) -> list[Literal]:
    """Extrait et classe les littéraux d'un fichier source."""
    source = path.read_text(encoding="utf-8")
    raws, mask = scan_literals(source)
    decls = _declarations(source)
    found: list[Literal] = []
    for raw in raws:
        if not raw.text.strip():
            continue
        call, arg_index = _call_context(mask, raw.start)
        function, in_tests = _scope_at(decls, raw.line)
        category = classify(
            raw.text,
            call,
            arg_index,
            _enclosing_opener(mask, raw.start),
            _arm_value(mask, raw.start),
        )
        found.append(
            Literal(
                path=relative,
                line=raw.line,
                text=raw.text,
                function=function,
                in_tests=in_tests,
                call=call,
                arg_index=arg_index,
                category=category,
                detail=detail_of(raw.text, call),
            )
        )
    return found


def collect_sources(root: Path, sources: str = DEFAULT_SOURCES) -> list[Path]:
    """Liste les fichiers `.rs` du dossier client, triés."""
    directory = root / sources
    if not directory.is_dir():
        return []
    return sorted(directory.glob("*.rs"))


def key_status(en: dict[str, str], fr: dict[str, str], key: str) -> str:
    """Statut d'une clé dans les blobs EN et FR."""
    in_en, in_fr = key in en, key in fr
    if not in_en and not in_fr:
        return "missing_both"
    if not in_en:
        return "missing_en"
    if not in_fr:
        return "missing_fr"
    empty_en = not en[key].strip()
    empty_fr = not fr[key].strip()
    if empty_en and empty_fr:
        return "empty_both"
    if empty_en:
        return "empty_en"
    if empty_fr:
        return "empty_fr"
    return "ok"


PROBLEM_STATUSES = {
    "missing_both",
    "missing_en",
    "missing_fr",
    "empty_both",
    "empty_en",
    "empty_fr",
}


def build_report(
    literals: list[Literal],
    root: Path,
    lang_dir: Path | None = None,
    files: list[str] | None = None,
) -> dict:
    """Assemble le rapport (dict sérialisable en JSON)."""
    en_map: dict[str, str] = {}
    fr_map: dict[str, str] = {}
    sources: dict[str, dict] = {}
    if lang_dir is not None:
        en = load_lang(lang_dir / DEFAULT_EN_BLOB)
        fr = load_lang(lang_dir / DEFAULT_FR_BLOB)
        en_map, fr_map = en.entries, fr.entries
        for side, langfile in (("en", en), ("fr", fr)):
            sources[side] = {
                "blob": langfile.path.name,
                "entries": len(langfile.entries),
                "empty": len(langfile.empty_keys),
            }

    product = [lit for lit in literals if not lit.in_tests]
    tests = [lit for lit in literals if lit.in_tests]

    keys: dict[str, list[Literal]] = {}
    for lit in product:
        if lit.category == CAT_KEY:
            keys.setdefault(lit.text, []).append(lit)

    key_rows = []
    for key in sorted(keys):
        occurrences = keys[key]
        status = key_status(en_map, fr_map, key) if en_map or fr_map else None
        key_rows.append(
            {
                "key": key,
                "status": status,
                "occurrences": len(occurrences),
                "files": sorted({lit.path for lit in occurrences}),
                "functions": sorted({lit.function for lit in occurrences}),
                "lines": sorted(f"{lit.path}:{lit.line}" for lit in occurrences),
            }
        )

    def counts(items: list[Literal]) -> dict:
        out = {category: sum(1 for i in items if i.category == category) for category in CATEGORIES}
        out["ui"] = sum(1 for i in items if i.detail == "ui" and i.category == CAT_TEXT)
        out["journal"] = sum(1 for i in items if i.detail == "journal" and i.category == CAT_TEXT)
        out["chemin"] = sum(1 for i in items if i.detail == "chemin" and i.category == CAT_TEXT)
        return out

    file_rows = []
    for path in files or sorted({lit.path for lit in product + tests}):
        own = [lit for lit in product if lit.path == path]
        own_tests = [lit for lit in tests if lit.path == path]
        screens: dict[str, list[Literal]] = {}
        for lit in own:
            screens.setdefault(lit.function, []).append(lit)
        screen_rows = []
        for name in sorted(screens):
            items = screens[name]
            screen_rows.append(
                {
                    "id": name,
                    "counts": counts(items),
                    "keys": sorted({i.text for i in items if i.category == CAT_KEY}),
                    "texts": [
                        {"line": i.line, "text": i.text, "call": i.call}
                        for i in items
                        if i.category == CAT_TEXT
                    ],
                    "idents": sorted({i.text for i in items if i.category == CAT_IDENT}),
                    "tokens": sorted({i.text for i in items if i.category == CAT_TOKEN}),
                }
            )
        file_rows.append(
            {
                "path": path,
                "counts": counts(own),
                "test_counts": counts(own_tests),
                "lines": len({i.line for i in own}),
                "screens": screen_rows,
                "texts": [
                    {
                        "line": i.line,
                        "function": i.function,
                        "text": i.text,
                        "call": i.call,
                        "detail": i.detail,
                    }
                    for i in own
                    if i.category == CAT_TEXT
                ],
            }
        )

    catalog_keys = {key for screen in R13_SCREENS for key in screen.get("keys", [])}
    used_keys = set(keys)
    totals = counts(product)
    unique_texts = sorted({lit.text for lit in product if lit.category == CAT_TEXT})
    unique_ui = sorted(
        {
            lit.text
            for lit in product
            if lit.category == CAT_TEXT and lit.detail == "ui"
        }
    )
    return {
        "tool": "tools/audit_ui_lang.py",
        "root": str(root),
        "lang_dir": str(lang_dir) if lang_dir else None,
        "sources": sources,
        "summary": {
            "files": len(file_rows),
            "literals": len(product),
            "keys": totals[CAT_KEY],
            "keys_unique": len(key_rows),
            "hardcoded": totals[CAT_TEXT],
            "hardcoded_unique": len(unique_texts),
            "ui": totals["ui"],
            "ui_unique": len(unique_ui),
            "journal": totals["journal"],
            "chemin": totals["chemin"],
            "idents": totals[CAT_IDENT],
            "tokens": totals[CAT_TOKEN],
            "test_literals": len(tests),
            "keys_problem": sum(1 for row in key_rows if row["status"] in PROBLEM_STATUSES),
            "keys_unresolved": sum(1 for row in key_rows if row["status"] is None),
        },
        "catalog": {
            "available": bool(R13_SCREENS),
            "listed_keys": len(catalog_keys),
            "used_not_listed": sorted(used_keys - catalog_keys),
            "listed_not_used": sorted(catalog_keys - used_keys) if R13_SCREENS else [],
        },
        "keys": key_rows,
        "files": file_rows,
        "hardcoded_unique": unique_texts,
        "ui_unique": unique_ui,
    }


def _cell(value: str) -> str:
    text = value.replace("\r", " ").replace("\n", "\\n").replace("\t", " ")
    return text.replace("|", "\\|").replace("`", "'")


def render_markdown(report: dict) -> str:
    """Rend le rapport en Markdown (synthèse, clés, chaînes par fichier)."""
    out: list[str] = []
    out.append("# Audit des libellés d'interface (sortie tools/audit_ui_lang.py)")
    out.append("")
    out.append(
        "> Généré localement ; ne pas committer les sorties produites avec un "
        "cache `.LANG` réel."
    )
    out.append("")
    summary = report["summary"]
    out.append("## Synthèse")
    out.append("")
    out.append("| Métrique | Valeur |")
    out.append("|---|---|")
    out.append(f"| Fichiers scannés | {summary['files']} |")
    out.append(f"| Littéraux (hors tests) | {summary['literals']} |")
    out.append(f"| Clés `.LANG` (occurrences) | {summary['keys']} |")
    out.append(f"| Clés `.LANG` distinctes | {summary['keys_unique']} |")
    out.append(f"| Chaînes à localiser (occurrences) | {summary['hardcoded']} |")
    out.append(f"| Chaînes à localiser (distinctes) | {summary['hardcoded_unique']} |")
    out.append(f"| Identifiants techniques | {summary['idents']} |")
    out.append(f"| Jetons | {summary['tokens']} |")
    out.append(f"| Littéraux dans les tests | {summary['test_literals']} |")
    if report.get("lang_dir"):
        out.append(f"| Clés en problème (cache `.LANG`) | {summary['keys_problem']} |")
    out.append("")

    out.append("## Clés `.LANG` par fichier")
    out.append("")
    out.append("| Clé | Statut | Occurrences | Fichiers |")
    out.append("|---|---|---|---|")
    for row in report["keys"]:
        status = row["status"] or "non vérifié"
        out.append(
            f"| `{row['key']}` | {status} | {row['occurrences']} | "
            f"{', '.join(row['files'])} |"
        )
    out.append("")
    catalog = report.get("catalog", {})
    if catalog.get("available"):
        out.append("## Écarts avec l'inventaire R13 (`tools/ui_reborn_labels.py`)")
        out.append("")
        out.append(
            f"Clés utilisées par le code et absentes de l'inventaire R13 : "
            f"{len(catalog['used_not_listed'])}"
        )
        out.append("")
        for key in catalog["used_not_listed"]:
            out.append(f"- `{key}`")
        out.append("")
        out.append(
            f"Clés de l'inventaire R13 non utilisées par le code : "
            f"{len(catalog['listed_not_used'])}"
        )
        out.append("")

    for entry in report["files"]:
        out.append(f"## `{entry['path']}`")
        out.append("")
        counts = entry["counts"]
        out.append(
            f"Clés : {counts[CAT_KEY]} — à localiser : {counts[CAT_TEXT]} — "
            f"identifiants : {counts[CAT_IDENT]} — jetons : {counts[CAT_TOKEN]}"
        )
        out.append("")
        out.append("| Écran / fonction | Clés | À localiser | Identifiants | Jetons |")
        out.append("|---|---|---|---|---|")
        for screen in entry["screens"]:
            row = screen["counts"]
            out.append(
                f"| `{screen['id']}` | {row[CAT_KEY]} | {row[CAT_TEXT]} | "
                f"{row[CAT_IDENT]} | {row[CAT_TOKEN]} |"
            )
        out.append("")
        if entry["texts"]:
            out.append("Chaînes codées en dur à localiser :")
            out.append("")
            out.append("| Ligne | Fonction | Appel | Texte |")
            out.append("|---|---|---|---|")
            for item in entry["texts"]:
                out.append(
                    f"| {item['line']} | `{item['function']}` | "
                    f"`{item['call']}` | `{_cell(item['text'])}` |"
                )
            out.append("")
    return "\n".join(out)


def render_json(report: dict) -> str:
    """Rend le rapport en JSON indenté."""
    return json.dumps(report, ensure_ascii=False, indent=1) + "\n"


def has_hardcoded(report: dict) -> bool:
    """Vrai s'il reste une chaîne affichée codée en dur."""
    return report["summary"]["hardcoded"] > 0


def has_key_problems(report: dict) -> bool:
    """Vrai si une clé extraite est absente ou vide dans le cache croisé."""
    return report["summary"]["keys_problem"] > 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=None, help="racine du dépôt à scanner")
    parser.add_argument(
        "--sources",
        default=DEFAULT_SOURCES,
        help=f"dossier des sources Rust, relatif à --root (défaut : {DEFAULT_SOURCES})",
    )
    parser.add_argument(
        "--lang-dir",
        default=None,
        help=f"croise les clés avec ce cache .LANG (défaut si fourni : {DEFAULT_LANG_DIR})",
    )
    parser.add_argument("--en-blob", default=DEFAULT_EN_BLOB)
    parser.add_argument("--fr-blob", default=DEFAULT_FR_BLOB)
    parser.add_argument("--md", default=None, help="écrit le Markdown dans ce fichier")
    parser.add_argument("--json", dest="json_path", default=None, help="écrit le JSON")
    parser.add_argument("--list-files", action="store_true", help="liste les fichiers lus")
    parser.add_argument(
        "--strict",
        action="store_true",
        help="code retour 1 si clé absente/vide ou chaîne codée en dur",
    )
    args = parser.parse_args(argv)

    root = Path(args.root).resolve() if args.root else DEFAULT_ROOT
    paths = collect_sources(root, args.sources)
    if args.list_files:
        for path in paths:
            print(path.relative_to(root))
        return 0
    if not paths:
        print(f"Aucune source Rust dans {root / args.sources}", file=sys.stderr)
        return 2

    literals: list[Literal] = []
    names: list[str] = []
    for path in paths:
        relative = str(path.relative_to(root))
        names.append(relative)
        literals.extend(extract_file(path, relative))

    lang_dir = Path(args.lang_dir).expanduser() if args.lang_dir else None
    if lang_dir is not None:
        if not (lang_dir / args.en_blob).is_file() or not (lang_dir / args.fr_blob).is_file():
            print(f"Blob .LANG introuvable dans {lang_dir}", file=sys.stderr)
            return 2

    report = build_report(literals, root, lang_dir, names)
    markdown = render_markdown(report)
    payload = render_json(report)
    if args.md:
        Path(args.md).write_text(markdown, encoding="utf-8")
    if args.json_path:
        Path(args.json_path).write_text(payload, encoding="utf-8")
    if not args.md and not args.json_path:
        print(markdown, end="")

    summary = report["summary"]
    print(
        f"{summary['files']} fichier(s), {summary['keys_unique']} clé(s) .LANG, "
        f"{summary['hardcoded']} chaîne(s) à localiser, {summary['tokens']} jeton(s), "
        f"{summary['idents']} identifiant(s)",
        file=sys.stderr,
    )
    if args.strict and (has_hardcoded(report) or has_key_problems(report)):
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
