#!/usr/bin/env python3
"""Run a reproducible validation suite of PNG pairs. See research/35-validation-1to1.md."""

import argparse
import hashlib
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
MANIFEST_KEYS = {"defaults", "profiles", "scenarios"}
DEFAULT_KEYS = {"threshold", "max_diff_ratio", "crop"}
SCENARIO_KEYS = {"name", "original", "reborn", "screen", "profile",
                 "threshold", "max_diff_ratio", "crop"}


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


def validate_settings(obj, where, base, allowed=DEFAULT_KEYS):
    if not isinstance(obj, dict):
        raise ValueError(f"{where}: expected an object")
    unknown = set(obj) - allowed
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


def validate_profiles(data, defaults):
    profiles = {}
    if "profiles" not in data:
        return profiles
    raw_profiles = data["profiles"]
    if not isinstance(raw_profiles, dict):
        raise ValueError("manifest.profiles: expected an object")
    for name in sorted(raw_profiles):
        where = f"manifest.profiles.{name}"
        profile_name = validate_string(name, where, "profile name")
        profiles[profile_name] = validate_settings(
            raw_profiles[name], where, defaults, DEFAULT_KEYS)
    return profiles


def load_manifest(path, default_profile=None):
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
    profiles = validate_profiles(data, defaults)
    if default_profile is not None and default_profile not in profiles:
        raise ValueError(f"--profile: unknown profile {default_profile}")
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
        if "profile" in raw:
            profile_name = validate_string(raw["profile"], where, "profile")
            if profile_name not in profiles:
                raise ValueError(f"{where}: unknown profile {profile_name}")
        else:
            profile_name = default_profile
        base = profiles[profile_name] if profile_name is not None else defaults
        settings = validate_settings(raw, where, base, SCENARIO_KEYS)
        name = validate_string(raw["name"], where, "name")
        if name in names:
            raise ValueError(f"{where}: duplicate scenario name")
        names.add(name)
        screen = None
        if "screen" in raw:
            screen = validate_string(raw["screen"], where, "screen")
        original = validate_string(raw["original"], where, "original")
        reborn = validate_string(raw["reborn"], where, "reborn")
        result.append({
            "name": name,
            "screen": screen,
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


def run_manifest(manifest_path, diff_dir=None, profile=None):
    scenarios = load_manifest(manifest_path, profile)
    if diff_dir is not None:
        diff_dir.mkdir(parents=True, exist_ok=True)
    results = []
    for index, scenario in enumerate(scenarios, start=1):
        result = run_scenario(scenario, diff_dir, index)
        results.append({"name": scenario["name"], "screen": scenario["screen"], **result})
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


def load_baseline(path):
    def reject_constant(value):
        raise ValueError(f"baseline: non-finite number {value}")

    try:
        data = json.loads(path.read_text(encoding="utf-8"), parse_constant=reject_constant)
    except json.JSONDecodeError as exc:
        raise ValueError(f"baseline: invalid JSON: {exc}") from exc
    if not isinstance(data, dict) or not isinstance(data.get("scenarios"), list):
        raise ValueError("baseline: expected an object with scenarios")
    statuses = {}
    for index, raw in enumerate(data["scenarios"]):
        where = f"baseline.scenarios[{index}]"
        if not isinstance(raw, dict):
            raise ValueError(f"{where}: expected an object")
        name = validate_string(raw.get("name"), where, "name")
        if name in statuses:
            raise ValueError(f"{where}: duplicate scenario name")
        status = raw.get("status")
        if status not in EXIT_CODES:
            raise ValueError(f"{where}: invalid status")
        statuses[name] = status
    return statuses


def apply_baseline(result, baseline_path):
    previous = load_baseline(baseline_path)
    current = {r["name"]: r["status"] for r in result["scenarios"]}
    regressions = []
    for scenario in result["scenarios"]:
        name = scenario["name"]
        if name not in previous:
            continue
        before, after = previous[name], scenario["status"]
        if EXIT_CODES[after] > EXIT_CODES[before]:
            regressions.append({"name": name, "previous": before, "current": after})
    added = [r["name"] for r in result["scenarios"] if r["name"] not in previous]
    removed = sorted(name for name in previous if name not in current)
    baseline = {
        "status": "regressed" if regressions else "ok",
        "regressions": regressions,
        "added": added,
        "removed": removed,
    }
    result["baseline"] = baseline
    if regressions and result["status"] == "pass":
        result["status"] = "fail"
    return result


def _escape_cell(value):
    if value is None:
        return "-"
    text = str(value).replace("\r", " ").replace("\n", " ").replace("|", "\\|")
    return text or "-"


def format_markdown(result):
    summary = result.get("summary", {})
    lines = ["# Validation scenarios report", ""]
    lines.append(f"- Status: `{result.get('status', 'error')}`")
    if summary:
        lines.append(
            f"- Summary: {summary['total']} total, {summary['pass']} pass, "
            f"{summary['fail']} fail, {summary['error']} error")
    if "error" in result:
        lines.append(f"- Error: {_escape_cell(result['error'])}")
    lines.append("")

    groups = []
    by_screen = {}
    for scenario in result.get("scenarios", []):
        screen = scenario.get("screen") or "Ungrouped"
        if screen not in by_screen:
            by_screen[screen] = []
            groups.append(screen)
        by_screen[screen].append(scenario)
    if groups:
        lines.append("## Scenarios by screen")
        lines.append("")
        for screen in groups:
            lines.append(f"### {_escape_cell(screen)}")
            lines.append("")
            lines.append("| Scenario | Status | Diff px | Diff ratio | MAE | PSNR | "
                         "Threshold | Max ratio | Crop | Error |")
            lines.append("|---|---|---|---|---|---|---|---|---|---|")
            for scenario in by_screen[screen]:
                crop = scenario.get("crop")
                crop_text = ",".join(str(v) for v in crop) if crop else "-"
                lines.append("| " + " | ".join(_escape_cell(value) for value in (
                    scenario.get("name"),
                    scenario.get("status"),
                    scenario.get("diff_pixels"),
                    scenario.get("diff_ratio"),
                    scenario.get("mae"),
                    scenario.get("psnr"),
                    scenario.get("threshold"),
                    scenario.get("max_diff_ratio"),
                    crop_text,
                    scenario.get("error"),
                )) + " |")
            lines.append("")

    if "baseline" in result:
        baseline = result["baseline"]
        lines.append("## Baseline")
        lines.append("")
        lines.append(f"- Result: `{baseline['status']}`")
        if baseline["regressions"]:
            for item in baseline["regressions"]:
                lines.append(
                    f"- Regression: `{_escape_cell(item['name'])}` "
                    f"({item['previous']} -> {item['current']})")
        else:
            lines.append("- Regressions: none")
        lines.append("- Added: " + (", ".join(
            f"`{_escape_cell(n)}`" for n in baseline["added"]) or "none"))
        lines.append("- Removed: " + (", ".join(
            f"`{_escape_cell(n)}`" for n in baseline["removed"]) or "none"))
        lines.append("")
    return "\n".join(lines)


def _inside_git(path):
    path = path.resolve()
    for item in (path, *path.parents):
        if (item / ".git").exists():
            return True
    return False


def _sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(65536), b""):
            digest.update(block)
    return digest.hexdigest()


def _copy_checked(src, dst):
    data = src.read_bytes()
    if dst.exists():
        if dst.read_bytes() != data:
            raise ValueError(f"archive: refusing to overwrite existing {dst}")
        return
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_bytes(data)


def archive_references(manifest_path, dest):
    """Copy synthetic/local reference captures and the manifest outside Git."""
    dest = Path(dest)
    if _inside_git(dest):
        raise ValueError("archive: destination must be outside a Git repository")
    scenarios = load_manifest(manifest_path)
    dest.mkdir(parents=True, exist_ok=True)
    captures = []
    for index, scenario in enumerate(scenarios, start=1):
        safe = re.sub(r"[^A-Za-z0-9._-]+", "_", scenario["name"]).strip("._") or "scenario"
        for role in ("original", "reborn"):
            src = Path(scenario[role]).resolve()
            suffix = src.suffix.lower() or ".png"
            rel = f"{role}/{index:02d}-{safe}{suffix}"
            dst = dest / rel
            _copy_checked(src, dst)
            captures.append({
                "scenario": scenario["name"],
                "screen": scenario["screen"],
                "role": role,
                "file": rel,
                "sha256": _sha256(dst),
            })
    manifest_copy = dest / "manifest.json"
    manifest_data = Path(manifest_path).read_bytes()
    if manifest_copy.exists() and manifest_copy.read_bytes() != manifest_data:
        raise ValueError(f"archive: refusing to overwrite existing {manifest_copy}")
    manifest_copy.write_bytes(manifest_data)
    index_data = {
        "schema": 1,
        "manifest": "manifest.json",
        "manifest_sha256": hashlib.sha256(manifest_data).hexdigest(),
        "captures": captures,
    }
    index_text = json.dumps(index_data, allow_nan=False, sort_keys=True) + "\n"
    index_path = dest / "archive.json"
    if index_path.exists() and index_path.read_text(encoding="utf-8") != index_text:
        raise ValueError(f"archive: refusing to overwrite existing {index_path}")
    index_path.write_text(index_text, encoding="utf-8")
    return index_data


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def parse_args():
    ap = Parser(description=__doc__, allow_abbrev=False)
    ap.add_argument("manifest", type=Path, help="JSON validation scenario manifest")
    ap.add_argument("--report", type=Path, help="also write the JSON report to this file")
    ap.add_argument("--diff-dir", type=Path,
                    help="write numbered difference PNGs for comparable scenarios")
    ap.add_argument("--markdown", type=Path,
                    help="also write a Markdown summary to this file")
    ap.add_argument("--baseline", type=Path,
                    help="previous JSON report; flag any status regression")
    ap.add_argument("--profile", help="manifest profile used when a scenario has none")
    ap.add_argument("--archive", type=Path,
                    help="copy manifest and captures to a local folder outside Git")
    return ap.parse_args()


def _check_outputs(args, manifest_path):
    outputs = [p for p in (args.report, args.markdown, args.archive) if p is not None]
    inputs = [manifest_path]
    if args.baseline is not None:
        inputs.append(args.baseline)
    resolved_inputs = [p.resolve() for p in inputs]
    for output in outputs:
        if output.resolve() == manifest_path.resolve():
            raise ValueError(f"{output}: output would overwrite the manifest")
        if output.resolve() in resolved_inputs:
            raise ValueError(f"{output}: output would overwrite an input")
    for i, first in enumerate(outputs):
        for second in outputs[i + 1:]:
            if first.resolve() == second.resolve():
                raise ValueError(f"{first}: output paths must differ")


def main():
    try:
        args = parse_args()
        _check_outputs(args, args.manifest)
        result = run_manifest(args.manifest, args.diff_dir, args.profile)
        if args.baseline is not None:
            apply_baseline(result, args.baseline)
        if args.report is not None:
            args.report.write_text(json.dumps(result, allow_nan=False, sort_keys=True) + "\n",
                                   encoding="utf-8")
        if args.markdown is not None:
            args.markdown.write_text(format_markdown(result), encoding="utf-8")
        if args.archive is not None:
            archive_references(args.manifest, args.archive)
    except (OSError, ValueError, struct.error, zlib.error) as exc:
        result = {"schema": 1, "status": "error", "error": str(exc)}
    print(json.dumps(result, allow_nan=False, sort_keys=True))
    return EXIT_CODES[result["status"]]


if __name__ == "__main__":
    sys.exit(main())
