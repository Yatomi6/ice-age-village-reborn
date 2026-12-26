#!/usr/bin/env python3
"""Audit cache/table/parser coverage without copying cache data into the repo."""
from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path, PurePosixPath


@dataclass(frozen=True)
class ParserSpec:
    source: str
    function: str
    language: str = "rust"


TABLE_PARSERS = {
    "21_000": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_indexed_floats"),
    "21_001": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_elements"),
    "21_002": ParserSpec("crates/reborn-formats/src/shop.rs", "parse_market_prices"),
    "21_003": ParserSpec("crates/reborn-formats/src/quests.rs", "parse_quests"),
    "21_004": ParserSpec("crates/reborn-formats/src/quests.rs", "parse_tasks"),
    "21_005": ParserSpec("crates/reborn-formats/src/collections.rs", "parse_achievements"),
    "21_006": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_006"),
    "21_007": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_007"),
    "21_008": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_008"),
    "21_009": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_groups"),
    "21_010": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_010"),
    "21_011": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_levels"),
    "21_012": ParserSpec("crates/reborn-formats/src/collections.rs", "parse_collections"),
    "21_013": ParserSpec("crates/reborn-formats/src/npcs.rs", "parse_npc_villages"),
    "21_014": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_events"),
    "21_015": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_frenzy_config"),
    "21_016": ParserSpec("crates/reborn-formats/src/projects.rs", "parse_project_levels"),
    "21_017": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_017"),
    "21_018": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_018"),
    "21_019": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_currencies"),
    "21_020": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_020_fields"),
    "21_021": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_credits"),
    "21_022": ParserSpec("crates/reborn-formats/src/vip.rs", "parse_vip_levels"),
    "21_023": ParserSpec("crates/reborn-formats/src/vip.rs", "parse_vip_benefits"),
    "21_024": ParserSpec("crates/reborn-formats/src/vip.rs", "parse_vip_benefit_info"),
    "21_025": ParserSpec("crates/reborn-formats/src/vip.rs", "parse_labels"),
    "21_026": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_026"),
    "21_027": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_countries"),
    "21_028": ParserSpec("crates/reborn-formats/src/tables_extra.rs", "parse_21_028"),
    "21_029": ParserSpec("crates/reborn-formats/src/tables.rs", "parse_level_progress"),
    "21_030": ParserSpec("crates/reborn-formats/src/animal_levels.rs", "parse_animal_tiers"),
}

TABLE_IDS = {f"21_{number:03d}" for number in range(31)}
TABLE_NAME = re.compile(r"^(21_\d{3})\.bin$")


def _source_has_function(source: str, function: str, language: str) -> bool:
    if language == "python":
        pattern = rf"^\s*def\s+{re.escape(function)}\s*\("
    else:
        pattern = rf"\bfn\s+{re.escape(function)}\s*\("
    return re.search(pattern, source, re.MULTILINE) is not None


def _source_test_count(source: str, language: str) -> int:
    if language == "python":
        return len(re.findall(r"^\s+def\s+test_[A-Za-z0-9_]+\s*\(", source, re.MULTILINE))
    return len(re.findall(r"#\s*\[\s*test\s*\]", source))


def _has_source_function(repo_root: Path, source_path: str, function: str) -> bool:
    try:
        source = (repo_root / source_path).read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return False
    return _source_has_function(source, function, "rust")


def _indexed_basenames(index: dict, group: str) -> set[str] | None:
    entries = index.get(group)
    if not isinstance(entries, list):
        return None
    names = set()
    for entry in entries:
        value = entry.get("output") if isinstance(entry, dict) else entry
        if isinstance(value, str):
            names.add(PurePosixPath(value.replace("\\", "/")).name)
    return names


def _cache_summary(cache: Path) -> tuple[dict[str, int], set[str], list[str], int | None]:
    counts: dict[str, int] = {}
    for group in ("tables", "lang", "textures", "meta", "amz", "audio", "wordlist", "fonts"):
        folder = cache / group
        counts[group] = sum(path.is_file() for path in folder.iterdir()) if folder.is_dir() else 0

    table_dir = cache / "tables"
    table_ids = set()
    if table_dir.is_dir():
        for path in table_dir.iterdir():
            if path.is_file():
                match = TABLE_NAME.fullmatch(path.name)
                if match:
                    table_ids.add(match.group(1))

    issues = []
    failures = None
    index_path = cache / "index.json"
    if index_path.is_file():
        try:
            index = json.loads(index_path.read_text(encoding="utf-8"))
        except (OSError, UnicodeError, json.JSONDecodeError):
            issues.append("index.json illisible ou JSON invalide")
        else:
            if not isinstance(index, dict):
                issues.append("index.json n’est pas un objet JSON")
            else:
                if isinstance(index.get("failed"), list):
                    failures = len(index["failed"])
                for group, folder in (("tables", "tables"), ("lang", "lang"), ("textures", "textures")):
                    indexed = _indexed_basenames(index, group)
                    if indexed is not None:
                        disk = {
                            path.name for path in (cache / folder).iterdir()
                            if path.is_file()
                        } if (cache / folder).is_dir() else set()
                        if indexed != disk:
                            issues.append(
                                f"index/{folder}: {len(indexed - disk)} sortie(s) absente(s), "
                                f"{len(disk - indexed)} fichier(s) non indexé(s)"
                            )
    else:
        issues.append("index.json absent")
    return counts, table_ids, issues, failures


def audit(cache: Path, repo_root: Path) -> str:
    counts, table_ids, index_issues, failures = _cache_summary(cache)
    expected_present = table_ids & TABLE_IDS
    missing = TABLE_IDS - table_ids
    extra = table_ids - TABLE_IDS

    lines = [
        "Audit Q3 — couverture des données (lecture seule)",
        f"Cache: {cache}",
        "Octets des fichiers du cache lus: non (noms et index JSON uniquement)",
        "",
        "Inventaire:",
        f"  Tables 21_000..21_030: {len(expected_present)}/31 présentes",
        f"  Langues: {counts['lang']} fichiers; textures PNG: "
        f"{sum(1 for p in (cache / 'textures').glob('*.png')) if (cache / 'textures').is_dir() else 0}; "
        f"métadonnées: {counts['meta']}; entrées AMZ extraites: {counts['amz']}",
        f"  Audio: {sum(1 for p in (cache / 'audio').glob('*.wav')) if (cache / 'audio').is_dir() else 0} WAV "
        f"({counts['audio']} fichiers au premier niveau); "
        f"listes de mots: {counts['wordlist']}; polices: {counts['fonts']}",
    ]
    if failures is not None:
        lines.append(f"  Conversions en échec dans l’index: {failures}")
    if missing:
        lines.append("  Tables attendues absentes: " + ", ".join(sorted(missing)))
    if extra:
        lines.append("  Tables hors plage 21_000..21_030: " + ", ".join(sorted(extra)))
    lines.append("  Cohérence de l’index: " + ("; ".join(index_issues) if index_issues else "conforme"))

    source_cache: dict[Path, str | None] = {}
    encoder = _has_source_function(repo_root, "crates/reborn-formats/src/table_roundtrip.rs", "encode_table")
    rows = []
    for table_id in sorted(expected_present):
        spec = TABLE_PARSERS.get(table_id)
        if spec is None:
            rows.append((table_id, "aucun parseur table identifié", "—", "—"))
            continue
        source_path = repo_root / spec.source
        if source_path not in source_cache:
            try:
                source_cache[source_path] = source_path.read_text(encoding="utf-8")
            except (OSError, UnicodeError):
                source_cache[source_path] = None
        source = source_cache[source_path]
        exists = source is not None and _source_has_function(source, spec.function, spec.language)
        tests = _source_test_count(source, spec.language) if source is not None else 0
        api = f"{spec.function} ({spec.source})" if exists else f"aucun parseur table identifié ({spec.function} absent)"
        rows.append((table_id, api, f"{tests} test(s) source" if exists else "—", "encode_table à vérifier" if encoder and exists else "non vérifié"))

    lines.extend(("", "Tables présentes — API source, tests du module et round-trip:"))
    for table_id, api, tests, roundtrip in rows:
        lines.append(f"  {table_id}: {api}; {tests}; {roundtrip}")

    unmapped = sorted(expected_present - TABLE_PARSERS.keys())
    declared_missing = sorted(
        table_id for table_id in expected_present & TABLE_PARSERS.keys()
        if not any(row[0] == table_id and not row[1].startswith("aucun parseur") for row in rows)
    )
    lines.extend(("", "Synthèse de couverture:"))
    lines.append(
        f"  Parseurs déclarés pour {len(expected_present & TABLE_PARSERS.keys())}/"
        f"{len(expected_present)} tables présentes; APIs source trouvées: "
        f"{len(expected_present & TABLE_PARSERS.keys()) - len(declared_missing)}"
    )
    lines.append("  Sans parseur enregistré: " + (", ".join(unmapped) if unmapped else "aucune"))
    if declared_missing:
        lines.append("  API déclarée mais non trouvée: " + ", ".join(declared_missing))
    if encoder:
        lines.append("  Round-trip non exécuté. Tester avec IAV_CACHE=<cache> cargo test "
                     "-p reborn-formats verifies_local_cached_tables")
    else:
        lines.append("  Round-trip des tables démontré: 0/31 (encode_table absent)")
    lang_parser = _has_source_function(
        repo_root, "crates/reborn-formats/src/lang.rs", "parse_lang"
    )
    bsprite_parser = _has_source_function(
        repo_root, "crates/reborn-formats/src/bsprite.rs", "parse_bsprite_header"
    )
    bsprite_decoder = _has_source_function(
        repo_root, "crates/reborn-formats/src/bsprite.rs", "decode_bsprite"
    )
    amz_parser = _has_source_function(
        repo_root, "crates/reborn-formats/src/amz.rs", "extract_amz"
    )
    lines.extend((
        f"  `.LANG`: parse_lang {'détecté' if lang_parser else 'absent'}; aucun encodeur "
        "n’est déclaré et le parseur est permissif sur les fins tronquées.",
        f"  BSPRITE: parse_bsprite_header {'détecté' if bsprite_parser else 'absent'}, "
        f"decode_bsprite {'détecté' if bsprite_decoder else 'absent'}; les PNG/meta du "
        "cache ne prouvent pas un nouveau décodage depuis les blobs sources.",
        f"  AMZ: extract_amz {'détecté' if amz_parser else 'absent'}; les entrées extraites "
        "ne prouvent pas la complétude sans l’archive source.",
        "  Sauvegardes: hors du cache d’assets. Les tests de captures originelles sont "
        "ignorés par défaut et exigent `REBORN_CAPTURE_DIR`.",
        "",
        "Limite de mesure: audit statique des API/tests et inventaire du cache; le script "
        "n’exécute pas les parseurs Rust et ne lit pas les octets des tables.",
    ))
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=Path.home() / "iav-cache")
    parser.add_argument("--repo-root", type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args(argv)
    if not args.cache.is_dir():
        print(f"Erreur: cache absent ou non-répertoire: {args.cache}", file=sys.stderr)
        return 2
    print(audit(args.cache, args.repo_root))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
