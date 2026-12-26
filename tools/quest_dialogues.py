#!/usr/bin/env python3
"""Validate quest localization references against a local, read-only cache.

The JSON report contains counts and locale file identifiers only; it never
copies quest names, localization keys, or translated text into its output.
"""
from __future__ import annotations

import argparse
import json
import re
import struct
import sys
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

LANG_TERMINATOR = b"\x00\x00\x00\x1c"
MAX_RECORDS = 100_000
MAX_STRING = 65_535
LANGUAGE_LABELS = {
    "000": "EN",
    "001": "FR",
    "005": "JA",
    "006": "KO",
    "007": "ZH-Hans",
    "011": "AR",
    "012": "TH",
    "015": "ZH-Hant",
}
PRINTF_TOKEN = re.compile(
    r"(?<!%)%(?:[0-9]+\$)?[-+#0 ]*[0-9]*(?:\.[0-9]+)?"
    r"[hlLzjt]*[diouxXeEfFgGcsa]"
)
BRACE_TOKEN = re.compile(
    r"\{([A-Za-z_][A-Za-z_0-9]*|[0-9]+)(?:![rsa])?(?::[^{}]*)?\}"
)
LANGUAGE_FILE = re.compile(r"22\.pak_([0-9]{3})\.bin$")


class FormatError(ValueError):
    """Raised when an input file does not match its documented structure."""


class Reader:
    def __init__(self, data: bytes, label: str):
        self.data = data
        self.pos = 0
        self.label = label

    def take(self, size: int) -> bytes:
        if size < 0 or self.pos + size > len(self.data):
            raise FormatError(f"{self.label}: truncated input at byte {self.pos}")
        value = self.data[self.pos : self.pos + size]
        self.pos += size
        return value

    def u16(self) -> int:
        return struct.unpack("<H", self.take(2))[0]

    def u32(self) -> int:
        return struct.unpack("<I", self.take(4))[0]

    def string(self) -> str:
        size = self.u16()
        if size > MAX_STRING:
            raise FormatError(f"{self.label}: string exceeds format limit")
        try:
            return self.take(size).decode("utf-8")
        except UnicodeDecodeError as error:
            raise FormatError(f"{self.label}: invalid UTF-8 string") from error

    def finish(self) -> None:
        trailing = self.data[self.pos :]
        if len(trailing) > 8 or any(trailing):
            raise FormatError(f"{self.label}: unexpected trailing data")


@dataclass(frozen=True)
class Quest:
    name: str
    task_names: tuple[str, ...]
    localization_keys: tuple[str, ...]


@dataclass(frozen=True)
class Task:
    name: str
    localization_key: str


def _count(reader: Reader, allow_zero: bool = True) -> int:
    value = reader.u32()
    if value > MAX_RECORDS or (value == 0 and not allow_zero):
        raise FormatError(f"{reader.label}: invalid record count")
    return value


def parse_quests(data: bytes) -> list[Quest]:
    """Read names and localization references from table 21_003."""
    reader = Reader(data, "21_003")
    quests = []
    for _ in range(_count(reader)):
        name = reader.string()
        reader.u32()
        reader.u32()

        prereq_count = reader.u16()
        if prereq_count > 100:
            raise FormatError("21_003: unreasonable prerequisite count")
        for _ in range(prereq_count):
            reader.u16()
            reader.string()
            reader.u16()
            reader.string()

        task_count = reader.u16()
        if task_count > 100:
            raise FormatError("21_003: unreasonable task count")
        task_names = tuple(
            task_name
            for task_name in (reader.string() for _ in range(task_count))
            if task_name
        )
        reader.u32()
        reader.u32()
        reader.u32()
        reader.string()
        loc_intro = reader.string()
        reader.u32()
        loc_title = reader.string()
        loc_hint = reader.string()
        loc_end = reader.string()
        reader.u32()
        reader.string()

        for _ in range(4):
            reader.u32()
        extra_count = reader.u16()
        if extra_count > 100:
            raise FormatError("21_003: unreasonable extra-field count")
        for _ in range(extra_count):
            reader.u16()
        reader.u32()
        reader.u32()
        quests.append(
            Quest(
                name,
                task_names,
                (loc_intro, loc_title, loc_hint, loc_end),
            )
        )
    reader.finish()
    return quests


def parse_tasks(data: bytes) -> list[Task]:
    """Read task names and localization references from table 21_004."""
    reader = Reader(data, "21_004")
    tasks = []
    for _ in range(_count(reader)):
        name = reader.string()
        reader.u32()
        reader.u16()
        reader.u16()
        reader.u16()
        reader.u32()
        localization_key = reader.string()
        reader.u16()
        reader.u32()
        reader.string()
        reader.string()
        extra_count = reader.u32()
        if extra_count > MAX_RECORDS:
            raise FormatError("21_004: unreasonable entity count")
        for _ in range(extra_count):
            reader.string()
        tasks.append(Task(name, localization_key))
    reader.finish()
    return tasks


def parse_lang(data: bytes, label: str) -> tuple[dict[str, str], int, int]:
    """Parse .LANG entries, counting duplicate keys and invalid UTF-8 texts."""
    entries: dict[str, str] = {}
    duplicates = 0
    invalid_texts = 0
    pos = 0
    while pos < len(data):
        if data[pos : pos + len(LANG_TERMINATOR)] == LANG_TERMINATOR:
            pos += len(LANG_TERMINATOR)
            if pos != len(data):
                raise FormatError(f"{label}: bytes after terminator")
            break
        if pos + 2 > len(data):
            raise FormatError(f"{label}: truncated key length")
        key_size = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        if key_size == 0 or pos + key_size + 2 > len(data):
            raise FormatError(f"{label}: invalid or truncated key")
        try:
            key = data[pos : pos + key_size].decode("utf-8")
        except UnicodeDecodeError as error:
            raise FormatError(f"{label}: invalid UTF-8 key") from error
        pos += key_size
        text_size = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        if pos + text_size + 4 > len(data):
            raise FormatError(f"{label}: truncated text or section")
        text_bytes = data[pos : pos + text_size]
        try:
            text = text_bytes.decode("utf-8")
        except UnicodeDecodeError:
            invalid_texts += 1
            text = text_bytes.decode("utf-8", errors="replace")
        pos += text_size + 4
        if key in entries:
            duplicates += 1
        entries[key] = text
    return entries, duplicates, invalid_texts


def template_signature(text: str) -> tuple[tuple[str, int], ...]:
    tokens = Counter(f"printf:{token}" for token in PRINTF_TOKEN.findall(text))
    tokens.update(f"brace:{token}" for token in BRACE_TOKEN.findall(text))
    return tuple(sorted(tokens.items()))


def _locale_slot(path: Path) -> tuple[str, str]:
    match = LANGUAGE_FILE.fullmatch(path.name)
    slot = match.group(1) if match else path.stem
    return slot, LANGUAGE_LABELS.get(slot, f"slot-{slot}")


def analyze(cache: Path, expected_languages: int = 16) -> dict:
    """Analyze the two quest tables and all matching .LANG files in cache."""
    quest_path = cache / "tables" / "21_003.bin"
    task_path = cache / "tables" / "21_004.bin"
    quests = parse_quests(quest_path.read_bytes())
    tasks = parse_tasks(task_path.read_bytes())
    lang_paths = sorted((cache / "lang").glob("22.pak_*.bin"))
    if not lang_paths:
        raise FormatError(f"No 22.pak_*.bin files in {cache / 'lang'}")

    task_defs: dict[str, list[Task]] = {}
    for task in tasks:
        task_defs.setdefault(task.name, []).append(task)
    task_references = [name for quest in quests for name in quest.task_names]
    resolved_names = set(task_references) & task_defs.keys()
    missing_task_links = sum(name not in task_defs for name in task_references)
    ambiguous_task_links = sum(
        len(task_defs[name]) > 1 for name in task_references if name in task_defs
    )
    linked_tasks = [
        task_defs[name][0]
        for name in task_references
        if name in task_defs
    ]
    keys = {
        key
        for quest in quests
        for key in quest.localization_keys
        if key
    }
    keys.update(task.localization_key for task in linked_tasks if task.localization_key)

    english: dict[str, str] = {}
    reports = []
    for path in lang_paths:
        entries, duplicate_count, invalid_texts = parse_lang(
            path.read_bytes(), path.name
        )
        slot, label = _locale_slot(path)
        if slot == "000":
            english = entries
        present = keys & entries.keys()
        nonempty = {key for key in present if entries[key].strip()}
        same_as_english = 0
        template_mismatches = 0
        if slot != "000" and english:
            comparable = keys & english.keys() & entries.keys()
            for key in comparable:
                translated = entries[key]
                original = english[key]
                if translated.strip() and original.strip():
                    same_as_english += translated == original
                    template_mismatches += (
                        template_signature(translated)
                        != template_signature(original)
                    )
        reports.append(
            {
                "file": path.name,
                "slot": slot,
                "label": label,
                "entries": len(entries),
                "duplicate_keys": duplicate_count,
                "invalid_utf8_texts": invalid_texts,
                "referenced_keys": len(keys),
                "present_keys": len(present),
                "missing_keys": len(keys - entries.keys()),
                "blank_values": len(present - nonempty),
                "same_as_english": same_as_english,
                "template_mismatches": template_mismatches,
            }
        )

    quest_names = Counter(quest.name for quest in quests)
    task_names = Counter(task.name for task in tasks)
    return {
        "schema_version": 1,
        "expected_languages": expected_languages,
        "detected_languages": len(reports),
        "language_count_matches_expected": len(reports) == expected_languages,
        "english_baseline_present": any(report["slot"] == "000" for report in reports),
        "definitions": {
            "quests": len(quests),
            "tasks": len(tasks),
            "quest_task_links": len(task_references),
            "resolved_task_links": len(task_references) - missing_task_links,
            "distinct_referenced_localization_keys": len(keys),
        },
        "consistency": {
            "missing_task_links": missing_task_links,
            "ambiguous_task_links": ambiguous_task_links,
            "unreferenced_task_definitions": len(set(task_defs) - resolved_names),
            "duplicate_quest_names": sum(count > 1 for count in quest_names.values()),
            "duplicate_task_names": sum(count > 1 for count in task_names.values()),
            "empty_quest_localization_fields": sum(
                not key for quest in quests for key in quest.localization_keys
            ),
            "empty_linked_task_localization_keys": sum(
                not task.localization_key for task in linked_tasks
            ),
        },
        "languages": reports,
    }


def export_dialogues(cache: Path, output_dir: Path) -> None:
    """Write referenced translations to a new directory outside Git and cache."""
    cache = cache.resolve()
    output_dir = output_dir.resolve()
    repository = Path(__file__).resolve().parents[1]
    if (
        output_dir.is_relative_to(repository)
        or output_dir.is_relative_to(cache)
        or output_dir == cache
    ):
        raise ValueError("Export directory must be outside the repository and cache")
    if output_dir.exists():
        raise ValueError("Export directory already exists; refusing to overwrite")

    quests = parse_quests((cache / "tables" / "21_003.bin").read_bytes())
    tasks = parse_tasks((cache / "tables" / "21_004.bin").read_bytes())
    task_defs: dict[str, Task] = {}
    for task in tasks:
        task_defs.setdefault(task.name, task)
    keys = {
        key
        for quest in quests
        for key in quest.localization_keys
        if key
    }
    keys.update(
        task_defs[name].localization_key
        for quest in quests
        for name in quest.task_names
        if name in task_defs and task_defs[name].localization_key
    )

    exports = []
    for path in sorted((cache / "lang").glob("22.pak_*.bin")):
        entries, _, _ = parse_lang(path.read_bytes(), path.name)
        slot, label = _locale_slot(path)
        exports.append(
            (
                f"{path.stem}.json",
                {
                    "slot": slot,
                    "language": label,
                    "entries": {
                        key: entries[key] for key in sorted(keys) if key in entries
                    },
                },
            )
        )
    if not exports:
        raise FormatError(f"No 22.pak_*.bin files in {cache / 'lang'}")
    output_dir.mkdir(parents=True, exist_ok=False, mode=0o700)
    for filename, document in exports:
        (output_dir / filename).write_text(
            json.dumps(document, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--cache", type=Path, default=Path.home() / "iav-cache",
        help="read-only cache root (default: ~/iav-cache)",
    )
    parser.add_argument(
        "--expected-languages", type=int, default=16,
        help="expected number of language files (default: 16)",
    )
    parser.add_argument(
        "--export-dir",
        type=Path,
        help="optional extracted JSON output; must be a new directory outside Git and cache",
    )
    args = parser.parse_args(argv)
    if args.expected_languages < 1:
        parser.error("--expected-languages must be positive")
    try:
        report = analyze(args.cache, args.expected_languages)
        if args.export_dir is not None:
            export_dialogues(args.cache, args.export_dir)
    except (OSError, FormatError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    print(json.dumps(report, ensure_ascii=False, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
