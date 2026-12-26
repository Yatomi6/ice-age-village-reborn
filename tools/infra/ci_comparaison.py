#!/usr/bin/env python3
"""Run local V6 comparison profiles and publish reports without capture files."""

import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = ROOT / "tools"
sys.path.insert(0, str(TOOLS))

import playthrough_scenarios

SCENARIO_SCRIPT = TOOLS / "playthrough_scenarios.py"
DEFAULT_MANIFEST = Path.home() / "iav-validation" / "suite.json"
DEFAULT_OUTPUT = ROOT / "dist" / "comparaison"
EXIT_CODES = {"pass": 0, "fail": 1, "error": 2}


def _outside_repository(path, label):
    resolved = path.expanduser().resolve()
    if resolved.is_relative_to(ROOT.resolve()):
        raise ValueError(f"{label} must be outside the Git repository")
    return resolved


def _profile_file_name(name):
    safe = re.sub(r"[^A-Za-z0-9._-]+", "_", name).strip("._") or "profile"
    suffix = hashlib.sha256(name.encode("utf-8")).hexdigest()[:8]
    return f"{safe[:48]}-{suffix}"


def _redact(value, private_paths):
    if isinstance(value, str):
        for path in private_paths:
            value = value.replace(str(path), "<local capture>")
        return value
    if isinstance(value, list):
        return [_redact(item, private_paths) for item in value]
    if isinstance(value, dict):
        return {key: _redact(item, private_paths) for key, item in value.items()}
    return value


def _profile_trend(report):
    baseline = report.get("baseline")
    if baseline is None:
        return "baseline unavailable"
    return (f"{baseline['status']}: {len(baseline['regressions'])} regressions, "
            f"{len(baseline['added'])} added, {len(baseline['removed'])} removed")


def _escape_cell(value):
    return str(value).replace("\r", " ").replace("\n", " ").replace("|", "\\|")


def format_summary(result):
    lines = ["# V6 comparison CI", "", f"- Status: `{result['status']}`"]
    if result["status"] == "skipped":
        lines.extend(["", f"Skipped: {result['reason']}"])
    elif result.get("profiles"):
        lines.extend([
            "",
            "| Profile | Status | Pass | Fail | Error | Trend | Report |",
            "|---|---:|---:|---:|---:|---|---|",
        ])
        for profile in result["profiles"]:
            summary = profile["report"].get("summary", {})
            lines.append(
                f"| {_escape_cell(profile['name'])} | "
                f"`{profile['report']['status']}` | "
                f"{summary.get('pass', 0)} | {summary.get('fail', 0)} | "
                f"{summary.get('error', 0)} | {_profile_trend(profile['report'])} | "
                f"[Markdown]({profile['markdown']}) |")
    elif "error" in result:
        lines.extend(["", f"Error: {result['error']}"])
    return "\n".join(lines) + "\n"


def _write_summary(output_dir, result):
    output_dir.mkdir(parents=True, exist_ok=True)
    summary_path = output_dir / "summary.md"
    summary_path.write_text(format_summary(result), encoding="utf-8")
    (output_dir / "report.json").write_text(
        json.dumps(result, allow_nan=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8")
    step_summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if step_summary:
        with Path(step_summary).open("a", encoding="utf-8") as handle:
            handle.write(summary_path.read_text(encoding="utf-8"))


def _run(manifest, baseline, output_dir):
    raw = json.loads(manifest.read_text(encoding="utf-8"))
    playthrough_scenarios.load_manifest(manifest)
    profile_names = sorted(raw.get("profiles", {}))
    selected_profiles = [(name, name) for name in profile_names] or [("manifest", None)]

    private_paths = []
    for name, profile in selected_profiles:
        scenarios = playthrough_scenarios.load_manifest(manifest, profile)
        for scenario in scenarios:
            for key in ("original", "reborn"):
                source = _outside_repository(scenario[key], "Capture")
                private_paths.append(source)

    reports = []
    for name, profile in selected_profiles:
        file_name = _profile_file_name(name)
        report_path = output_dir / "profiles" / f"{file_name}.json"
        markdown_path = output_dir / "profiles" / f"{file_name}.md"
        report_path.parent.mkdir(parents=True, exist_ok=True)
        command = [
            sys.executable, str(SCENARIO_SCRIPT), str(manifest),
            "--report", str(report_path), "--markdown", str(markdown_path),
        ]
        if profile is not None:
            command.extend(["--profile", profile])
        if baseline is not None:
            command.extend(["--baseline", str(baseline)])
        completed = subprocess.run(command, capture_output=True, text=True, check=False)
        if not report_path.is_file() or not markdown_path.is_file():
            detail = completed.stderr.strip() or completed.stdout.strip()
            raise RuntimeError(f"scenario runner did not produce reports: {detail}")
        report = json.loads(report_path.read_text(encoding="utf-8"))
        report = _redact(report, private_paths)
        markdown = markdown_path.read_text(encoding="utf-8")
        for source in private_paths:
            markdown = markdown.replace(str(source), "<local capture>")
        report_path.write_text(
            json.dumps(report, allow_nan=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8")
        markdown_path.write_text(markdown, encoding="utf-8")
        if completed.returncode != EXIT_CODES.get(report.get("status")):
            raise RuntimeError("scenario runner exit code did not match its report")
        reports.append({
            "name": name,
            "report": report,
            "json": str(report_path.relative_to(output_dir)),
            "markdown": str(markdown_path.relative_to(output_dir)),
        })

    status = max((item["report"]["status"] for item in reports),
                 key=EXIT_CODES.__getitem__)
    return {"schema": 1, "status": status, "profiles": reports}


def main():
    output_dir = Path(os.environ.get("IAV_CI_REPORT_DIR", DEFAULT_OUTPUT)).resolve()
    manifest_setting = os.environ.get("IAV_VALIDATION_MANIFEST")
    manifest = Path(manifest_setting).expanduser() if manifest_setting else DEFAULT_MANIFEST
    try:
        if not manifest.exists():
            result = {
                "schema": 1,
                "status": "skipped",
                "reason": "no local V6 manifest is available; expected ~/iav-validation/suite.json",
                "profiles": [],
            }
        else:
            manifest = _outside_repository(manifest, "Validation manifest")
            if not manifest.is_file():
                raise ValueError("validation manifest must be a regular file")
            baseline_setting = os.environ.get("IAV_VALIDATION_BASELINE")
            baseline = None
            if baseline_setting:
                baseline = _outside_repository(Path(baseline_setting), "Baseline report")
                if not baseline.is_file():
                    raise ValueError("configured baseline report does not exist")
            result = _run(manifest, baseline, output_dir)
    except (OSError, ValueError, json.JSONDecodeError, RuntimeError) as error:
        result = {"schema": 1, "status": "error", "error": str(error), "profiles": []}

    _write_summary(output_dir, result)
    print(format_summary(result), end="")
    if result["status"] in EXIT_CODES:
        return EXIT_CODES[result["status"]]
    return 0


if __name__ == "__main__":
    sys.exit(main())
