#!/usr/bin/env python3
"""Run a reproducible validation suite of PNG pairs. See research/35-validation-1to1.md."""

import argparse
import json
import math
import re
import struct
import sys
import zlib
from pathlib import Path

from compare_captures import crop_rgb, compare, read_png, write_png

EXIT_CODES = {"pass": 0, "fail": 1, "error": 2}
DEFAULT_THRESHOLD = 8
DEFAULT_MAX_DIFF_RATIO = 0.0
MANIFEST_KEYS = {"defaults", "scenarios"}
DEFAULT_KEYS = {"threshold", "max_diff_ratio", "crop"}
SCENARIO_KEYS = {"name", "original", "reborn", "threshold", "max_diff_ratio", "crop"}


def is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def is_number(value):
    return (isinstance(value, (int, float)) and not isinstance(value, bool)
            and math.isfinite(value))


def validate_threshold(value, where):
    if not is_int(value) or not 0 <= value <= 255:
        raise ValueError(f"{where}: threshold must be an integer in 0..255")
    return value


def validate_ratio(value, where):
    if not is_number(value) or not 0 <= value <= 1:
        raise ValueError(f"{where}: max_diff_ratio must be a number in 0..1")
    return float(value)


def validate_crop(value, where):
    if value is None:
        return None
    if (not isinstance(value, list) or len(value) != 4
            or not all(is_int(v) for v in value)):
        raise ValueError(f"{where}: crop must be a list of four integers [X,Y,W,H]")
    x, y, w, h = value
    if x < 0 or y < 0 or w <= 0 or h <= 0:
        raise ValueError(f"{where}: crop needs nonnegative X,Y and positive W,H")
    return [x, y, w, h]


def validate_settings(obj, where, base):
    if not isinstance(obj, dict):
        raise ValueError(f"{where}: expected an object")
    unknown = set(obj) - (DEFAULT_KEYS if base is None else SCENARIO_KEYS)
    if unknown:
        raise ValueError(f"{where}: unknown field {sorted(unknown)[0]}")
    settings = dict(base) if base is not None else {
        "threshold": DEFAULT_THRESHOLD,
        "max_diff_ratio": DEFAULT_MAX_DIFF_RATIO,
        "crop": None,
    }
    if "threshold" in obj:
        settings["threshold"] = validate_threshold(obj["threshold"], where)
    if "max_diff_ratio" in obj:
        settings["max_diff_ratio"] = validate_ratio(obj["max_diff_ratio"], where)
    if "crop" in obj:
        settings["crop"] = validate_crop(obj["crop"], where)
    return settings


def validate_string(value, where, field):
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{where}: {field} must be a nonempty string")
    return value


def load_manifest(path):
    def reject_constant(value):
        raise ValueError(f"manifest: non-finite number {value}")

    try:
        data = json.loads(path.read_text(encoding="utf-8"), parse_constant=reject_constant)
    except json.JSONDecodeError as exc:
        raise ValueError(f"manifest: invalid JSON: {exc}") from exc
    if not isinstance(data, dict):
        raise ValueError("manifest: expected an object")
    unknown = set(data) - MANIFEST_KEYS
    if unknown:
        raise ValueError(f"manifest: unknown field {sorted(unknown)[0]}")
    if "scenarios" not in data:
        raise ValueError("manifest: missing scenarios")
    defaults = (validate_settings(data["defaults"], "manifest.defaults", None)
                if "defaults" in data else validate_settings({}, "manifest.defaults", None))
    scenarios = data["scenarios"]
    if not isinstance(scenarios, list) or not scenarios:
        raise ValueError("manifest: scenarios must be a nonempty array")
    names = set()
    result = []
    for index, raw in enumerate(scenarios):
        where = f"scenarios[{index}]"
        if not isinstance(raw, dict):
            raise ValueError(f"{where}: expected an object")
        for field in ("name", "original", "reborn"):
            if field not in raw:
                raise ValueError(f"{where}: missing {field}")
        settings = validate_settings(raw, where, defaults)
        name = validate_string(raw["name"], where, "name")
        if name in names:
            raise ValueError(f"{where}: duplicate scenario name")
        names.add(name)
        original = validate_string(raw["original"], where, "original")
        reborn = validate_string(raw["reborn"], where, "reborn")
        result.append({
            "name": name,
            "original": path.parent / original,
            "reborn": path.parent / reborn,
            **settings,
        })
    return result


def diff_filename(index, name):
    safe = re.sub(r"[^A-Za-z0-9._-]+", "_", name).strip("._") or "scenario"
    return f"{index:02d}-{safe}.png"


def run_scenario(scenario, diff_dir=None, index=0):
    settings = {
        "threshold": scenario["threshold"],
        "max_diff_ratio": scenario["max_diff_ratio"],
        "crop": scenario["crop"],
    }
    original, reborn = scenario["original"], scenario["reborn"]
    try:
        w1, h1, rgb1 = read_png(original)
        w2, h2, rgb2 = read_png(reborn)
        if (w1, h1) != (w2, h2):
            return {**settings, "status": "fail", "error": "size mismatch",
                    "original": [w1, h1], "reborn": [w2, h2]}
        if settings["crop"]:
            w1, h1, rgb1 = crop_rgb(w1, h1, rgb1, settings["crop"])
            w2, h2, rgb2 = crop_rgb(w2, h2, rgb2, settings["crop"])
        summary, diff = compare(w1, h1, rgb1, rgb2, settings["threshold"])
        if diff_dir is not None:
            diff_path = diff_dir / diff_filename(index, scenario["name"])
            if diff_path.exists() and any(diff_path.samefile(p) for p in (original, reborn)):
                raise ValueError("diff output would overwrite an input")
            write_png(diff_path, w1, h1, diff)
        ratio = summary["diff_pixels"] / (w1 * h1)
        return {**settings, **summary,
                "status": "pass" if ratio <= settings["max_diff_ratio"] else "fail"}
    except (OSError, ValueError, struct.error, zlib.error) as exc:
        return {**settings, "status": "error", "error": str(exc)}


def run_manifest(manifest_path, diff_dir=None):
    scenarios = load_manifest(manifest_path)
    if diff_dir is not None:
        diff_dir.mkdir(parents=True, exist_ok=True)
    results = []
    for index, scenario in enumerate(scenarios, start=1):
        result = run_scenario(scenario, diff_dir, index)
        results.append({"name": scenario["name"], **result})
    counts = {status: sum(r["status"] == status for r in results)
              for status in EXIT_CODES}
    status = max((r["status"] for r in results), key=EXIT_CODES.get)
    return {
        "schema": 1,
        "status": status,
        "summary": {
            "total": len(results),
            "pass": counts["pass"],
            "fail": counts["fail"],
            "error": counts["error"],
        },
        "scenarios": results,
    }


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def parse_args():
    ap = Parser(description=__doc__, allow_abbrev=False)
    ap.add_argument("manifest", type=Path, help="JSON validation scenario manifest")
    ap.add_argument("--report", type=Path, help="also write the JSON report to this file")
    ap.add_argument("--diff-dir", type=Path,
                    help="write numbered difference PNGs for comparable scenarios")
    return ap.parse_args()


def main():
    try:
        args = parse_args()
        if args.report is not None and args.report.resolve() == args.manifest.resolve():
            raise ValueError("--report would overwrite the manifest")
        result = run_manifest(args.manifest, args.diff_dir)
        if args.report is not None:
            args.report.write_text(json.dumps(result, allow_nan=False, sort_keys=True) + "\n",
                                   encoding="utf-8")
    except (OSError, ValueError, struct.error, zlib.error) as exc:
        result = {"schema": 1, "status": "error", "error": str(exc)}
    print(json.dumps(result, allow_nan=False, sort_keys=True))
    return EXIT_CODES[result["status"]]


if __name__ == "__main__":
    sys.exit(main())
