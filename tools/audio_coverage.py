#!/usr/bin/env python3
"""Check coverage between sfx/music identifiers and extracted audio banks.

Read-only stdlib tool. It cross-checks three local sources (never inside Git):

1. `~/iav-cache/tables/21_*.bin` — `sfx_*` / `m_*` identifiers referenced by
   the game tables (ASCII tokens between non-printable bytes).
2. `~/iav-cache/audio/manifest.tsv` + `*.wav` — extracted sound bank.
   Manifest columns (no header): label, wav, loop, bus, bank, group.
3. `soundpack` XML (from `~/iav-cache/amz/20.split_0001..0006` or an explicit
   `--soundpack` file): declared `<sound>` and `<event>` entries.

Usage:
    audio_coverage.py [CACHE_DIR] [--soundpack XML] [--tables-dir DIR]
                      [--json PATH] [--strict]

Defaults: CACHE_DIR = ~/iav-cache.
Report: missing table identifiers, case mismatches, duplicates, unreferenced
labels, XML/manifest mismatches, and counts by bank and by prefix family.
Exit code: 0 on success (findings are reported, not errors), 2 on unreadable
input, 1 with `--strict` when a referenced sound or WAV is missing.
"""
import json
import os
import re
import sys
from collections import Counter
from pathlib import Path

TOKEN_RE = re.compile(rb"[A-Za-z0-9_]+")
REF_RE = re.compile(r"^(?:sfx|m)_[A-Za-z0-9_]+$")
SOUND_TAG_RE = re.compile(r"<sound\s+([^>]*?)/?>")
EVENT_TAG_RE = re.compile(r"<event\s+([^>]*?)/?>")
ATTR_RE = re.compile(r'(\w+)="([^"]*)"')


def parse_manifest(path):
    """Parse manifest.tsv rows as dicts; keep order and duplicates."""
    rows = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line:
            continue
        cols = line.split("\t")
        if len(cols) != 6:
            raise ValueError(f"{path.name}:{number}: expected 6 columns, got {len(cols)}")
        label, wav, loop, bus, bank, group = cols
        rows.append({"label": label, "wav": wav, "loop": loop,
                     "bus": bus, "bank": bank, "group": group})
    return rows


def parse_soundpack_xml(text):
    """Return (sounds, events) dicts parsed from a soundpack XML string."""
    sounds = [dict(ATTR_RE.findall(m.group(1))) for m in SOUND_TAG_RE.finditer(text)]
    events = []
    for m in EVENT_TAG_RE.finditer(text):
        attrs = dict(ATTR_RE.findall(m.group(1)))
        values = [v.strip() for v in attrs.get("value", "").split(",") if v.strip()]
        events.append({"label": attrs.get("label", ""),
                       "type": attrs.get("type", ""),
                       "sounds": values})
    return sounds, events


def load_soundpack(cache, explicit=None):
    """Read soundpack XML from an explicit file or the AMZ `20.split_*` chunks."""
    if explicit:
        path = Path(explicit)
        return path.read_text(encoding="utf-8", errors="replace")
    amz = cache / "amz"
    splits = [amz / f"20.split_{i:04d}" for i in range(1, 7)]
    if not all(p.is_file() for p in splits):
        return None
    blob = b"".join(p.read_bytes() for p in splits)
    start = blob.find(b"<?xml")
    end = blob.find(b"</soundpack>")
    if start < 0 or end < 0:
        return None
    return blob[start:end + len(b"</soundpack>")].decode("utf-8", "replace")


def scan_table_refs(tables_dir):
    """Return {token: {"count": n, "tables": [sorted names]}} for all tables."""
    refs = {}
    tables_dir = Path(tables_dir)
    if not tables_dir.is_dir():
        return refs
    for path in sorted(tables_dir.glob("*.bin")):
        data = path.read_bytes()
        counts = Counter()
        for raw in TOKEN_RE.findall(data):
            try:
                token = raw.decode("ascii")
            except UnicodeDecodeError:
                continue
            if REF_RE.match(token):
                counts[token] += 1
        for token, count in counts.items():
            entry = refs.setdefault(token, {"count": 0, "tables": []})
            entry["count"] += count
            entry["tables"].append(path.name)
    return refs


def prefix_family(label):
    """Coarse family from the label prefix (used when no bank is known)."""
    if label.startswith("m_"):
        return "music"
    if label.startswith("sfx_ui_") or label.startswith("sfx_bbl_"):
        return "ui"
    if label.startswith("sfx_p_amb_"):
        return "p_amb"
    if label.startswith("sfx_amb_"):
        return "amb"
    return "sfx"


def analyze(cache_dir, soundpack_path=None, tables_dir=None):
    """Build the deterministic coverage report dict. Reads only, never writes."""
    cache = Path(cache_dir)
    audio_dir = cache / "audio"
    manifest_path = audio_dir / "manifest.tsv"
    tables = Path(tables_dir) if tables_dir else cache / "tables"
    if not manifest_path.is_file():
        raise FileNotFoundError(f"missing manifest: {manifest_path}")
    if not audio_dir.is_dir():
        raise FileNotFoundError(f"missing audio dir: {audio_dir}")

    rows = parse_manifest(manifest_path)
    labels = [r["label"] for r in rows]
    wavs = [r["wav"] for r in rows]
    disk_wavs = {p.name for p in audio_dir.glob("*.wav") if p.is_file()}

    manifest = {
        "rows": len(rows),
        "wav_files": len(disk_wavs),
        "missing_wav": sorted(w for w in set(wavs) if w not in disk_wavs),
        "orphan_wav": sorted(disk_wavs - set(wavs)),
        "duplicate_labels": dict(sorted((k, v) for k, v in Counter(labels).items() if v > 1)),
        "duplicate_wavs": dict(sorted((k, v) for k, v in Counter(wavs).items() if v > 1)),
        "empty_bank": sorted(r["label"] for r in rows if not r["bank"]),
    }

    xml_text = load_soundpack(cache, soundpack_path)
    soundpack = {"present": xml_text is not None}
    xml_label_bank = {}
    if xml_text is not None:
        sounds, events = parse_soundpack_xml(xml_text)
        for s in sounds:
            xml_label_bank[s.get("label", "")] = s.get("bank", "")
        xml_labels = [s.get("label", "") for s in sounds]
        xml_files = [s.get("filename", "") for s in sounds]
        manifest_set = set(labels)
        missing_events = []
        for ev in events:
            for ref in ev["sounds"]:
                if ref not in manifest_set:
                    missing_events.append({"event": ev["label"], "sound": ref})
        soundpack.update({
            "sounds": len(sounds),
            "unique_labels": len(set(xml_labels)),
            "duplicate_labels": dict(sorted(
                (k, v) for k, v in Counter(xml_labels).items() if v > 1)),
            "duplicate_filenames": dict(sorted(
                (k, v) for k, v in Counter(xml_files).items() if v > 1)),
            "whitespace": [
                {"label": s.get("label", ""), "filename": s.get("filename", "")}
                for s in sounds
                if s.get("label", "") != s.get("label", "").strip()
                or s.get("filename", "") != s.get("filename", "").strip()
            ],
            "non_mpc": [
                {"label": s.get("label", ""), "filename": s.get("filename", "")}
                for s in sounds
                if not s.get("filename", "").lower().endswith(".mpc")
            ],
            "missing_from_manifest": sorted(set(xml_labels) - manifest_set),
            "not_in_xml": sorted(manifest_set - set(xml_labels)),
            "events": len(events),
            "missing_event_refs": sorted(
                missing_events, key=lambda e: (e["event"], e["sound"])),
        })
    manifest["not_in_xml"] = sorted(
        r["label"] for r in rows
        if xml_text is not None and r["label"] not in xml_label_bank
    ) if xml_text is not None else []

    refs = scan_table_refs(tables)
    exact_set = set(labels)
    lower_map = {}
    for label in labels:
        lower_map.setdefault(label.lower(), label)
    resolved_exact = []
    resolved_ci = []
    missing_refs = []
    for token in sorted(refs):
        if token in exact_set:
            resolved_exact.append(token)
        elif token.lower() in lower_map:
            resolved_ci.append({"ref": token, "label": lower_map[token.lower()]})
        else:
            missing_refs.append({
                "ref": token,
                "tables": sorted(refs[token]["tables"]),
                "count": refs[token]["count"],
            })
    referenced_exact = set(resolved_exact)
    referenced_ci = {m["label"] for m in resolved_ci}
    referenced_labels = referenced_exact | referenced_ci

    table_report = {
        "tables_scanned": len(list(tables.glob("*.bin"))) if tables.is_dir() else 0,
        "references": sum(v["count"] for v in refs.values()),
        "unique": len(refs),
        "resolved_exact": len(resolved_exact),
        "resolved_ci": resolved_ci,
        "missing": missing_refs,
    }

    table_rows_by_label = {}
    for r in rows:
        table_rows_by_label.setdefault(r["label"], r)

    bank_family = {}
    for label in sorted(set(labels) | {m["ref"] for m in missing_refs}):
        row = table_rows_by_label.get(label)
        if row is not None:
            bank = row["bank"] or "extra"
        else:
            bank = xml_label_bank.get(label) or "unknown"
        entry = bank_family.setdefault(bank, {
            "available": 0, "referenced": 0, "unreferenced": 0, "missing_refs": 0})
        if row is not None:
            entry["available"] += 1
            if label in referenced_labels:
                entry["referenced"] += 1
            else:
                entry["unreferenced"] += 1
        else:
            entry["missing_refs"] += 1

    prefix_family_counts = {}
    for label in sorted(set(labels) | {m["ref"] for m in missing_refs}):
        fam = prefix_family(label)
        entry = prefix_family_counts.setdefault(fam, {
            "available": 0, "referenced": 0, "unreferenced": 0, "missing_refs": 0})
        if label in exact_set:
            entry["available"] += 1
            if label in referenced_labels:
                entry["referenced"] += 1
            else:
                entry["unreferenced"] += 1
        else:
            entry["missing_refs"] += 1

    report = {
        "manifest": manifest,
        "soundpack": soundpack,
        "tables": table_report,
        "families_by_bank": dict(sorted(bank_family.items())),
        "families_by_prefix": dict(sorted(prefix_family_counts.items())),
        "unreferenced": sorted(exact_set - referenced_labels),
    }
    return report


def _json_safe(obj):
    return dict(sorted(obj.items()))


def format_report(report):
    """Deterministic text report (French, same wording as the research note)."""
    lines = []
    man = report["manifest"]
    lines.append("=== Manifeste audio ===")
    lines.append(f"lignes: {man['rows']} | WAV sur disque: {man['wav_files']}")
    lines.append(f"WAV absents: {len(man['missing_wav'])}"
                 + (f" {man['missing_wav']}" if man["missing_wav"] else ""))
    lines.append(f"WAV orphelins: {len(man['orphan_wav'])}"
                 + (f" {man['orphan_wav']}" if man["orphan_wav"] else ""))
    lines.append(f"labels dupliqués: {len(man['duplicate_labels'])}"
                 + (f" {man['duplicate_labels']}" if man["duplicate_labels"] else ""))
    lines.append(f"WAV dupliqués: {len(man['duplicate_wavs'])}"
                 + (f" {man['duplicate_wavs']}" if man["duplicate_wavs"] else ""))
    lines.append(f"banque vide: {len(man['empty_bank'])}"
                 + (f" {man['empty_bank']}" if man["empty_bank"] else ""))

    sp = report["soundpack"]
    lines.append("")
    lines.append("=== Soundpack XML ===")
    if not sp["present"]:
        lines.append("XML absent (non analysé)")
    else:
        lines.append(
            f"sons: {sp['sounds']} | labels uniques: {sp['unique_labels']}"
            f" | événements: {sp['events']}")
        lines.append(f"labels dupliqués: {sp['duplicate_labels']}")
        lines.append(f"fichiers dupliqués: {sp['duplicate_filenames']}")
        lines.append(f"espaces parasites: {sp['whitespace']}")
        lines.append(f"non .mpc: {sp['non_mpc']}")
        lines.append(f"déclarés hors manifeste: {len(sp['missing_from_manifest'])}"
                     + (f" {sp['missing_from_manifest']}" if sp["missing_from_manifest"] else ""))
        lines.append(f"manifeste hors XML: {len(sp['not_in_xml'])}"
                     + (f" {sp['not_in_xml']}" if sp["not_in_xml"] else ""))
        lines.append(f"réfs d'événements absentes: {len(sp['missing_event_refs'])}"
                     + (f" {sp['missing_event_refs']}" if sp["missing_event_refs"] else ""))

    tab = report["tables"]
    lines.append("")
    lines.append("=== Tables (21_*.bin) ===")
    lines.append(f"fichiers scannés: {tab['tables_scanned']}"
                 f" | occurrences: {tab['references']} | identifiants uniques: {tab['unique']}")
    lines.append(f"résolus exactement: {tab['resolved_exact']}")
    lines.append(f"résolus par casse: {len(tab['resolved_ci'])}"
                 + (f" {tab['resolved_ci']}" if tab["resolved_ci"] else ""))
    lines.append(f"manquants: {len(tab['missing'])}")
    for item in tab["missing"]:
        lines.append(f"  - {item['ref']} (x{item['count']}, {', '.join(item['tables'])})")

    lines.append("")
    lines.append("=== Rapport par banque ===")
    for bank, row in report["families_by_bank"].items():
        lines.append(f"{bank}: dispo={row['available']} réf={row['referenced']}"
                     f" non_réf={row['unreferenced']} manquants={row['missing_refs']}")
    lines.append("")
    lines.append("=== Rapport par préfixe ===")
    for fam, row in report["families_by_prefix"].items():
        lines.append(f"{fam}: dispo={row['available']} réf={row['referenced']}"
                     f" non_réf={row['unreferenced']} manquants={row['missing_refs']}")
    lines.append("")
    lines.append(f"=== Non référencés par les tables ({len(report['unreferenced'])}) ===")
    for label in report["unreferenced"]:
        lines.append(f"  {label}")
    return "\n".join(lines) + "\n"


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    cache = Path(os.environ.get("HOME", ".")) / "iav-cache"
    json_path = None
    soundpack = None
    tables_dir = None
    strict = False
    positionals = []
    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg == "--json":
            i += 1
            if i >= len(argv):
                print("--json needs a path", file=sys.stderr)
                return 2
            json_path = Path(argv[i])
        elif arg == "--soundpack":
            i += 1
            if i >= len(argv):
                print("--soundpack needs a path", file=sys.stderr)
                return 2
            soundpack = Path(argv[i])
        elif arg == "--tables-dir":
            i += 1
            if i >= len(argv):
                print("--tables-dir needs a path", file=sys.stderr)
                return 2
            tables_dir = Path(argv[i])
        elif arg == "--strict":
            strict = True
        elif arg in ("-h", "--help"):
            print(__doc__.strip())
            return 0
        elif arg.startswith("-"):
            print(f"unknown option: {arg}", file=sys.stderr)
            return 2
        else:
            positionals.append(arg)
        i += 1
    if len(positionals) > 1:
        print("too many positional arguments", file=sys.stderr)
        return 2
    if positionals:
        cache = Path(positionals[0])
    try:
        report = analyze(cache, soundpack_path=soundpack, tables_dir=tables_dir)
    except (OSError, ValueError) as exc:
        print(f"audio_coverage: {exc}", file=sys.stderr)
        return 2
    sys.stdout.write(format_report(report))
    if json_path is not None:
        json_path.parent.mkdir(parents=True, exist_ok=True)
        json_path.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n",
                             encoding="utf-8")
    if strict:
        man = report["manifest"]
        tab = report["tables"]
        if man["missing_wav"] or tab["missing"]:
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
