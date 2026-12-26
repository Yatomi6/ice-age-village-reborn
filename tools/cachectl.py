"""Versioned, immutable local cache snapshots. Never modify a live cache."""
import argparse
import hashlib
import json
import os
import shutil
import tempfile
from pathlib import Path


def inventory(root):
    if not root.is_dir() or root.is_symlink():
        raise ValueError(f"Expected real directory: {root}")
    files = {}
    for folder, dirs, names in os.walk(root, onerror=raise_error):
        for name in sorted(dirs + names):
            path = Path(folder, name)
            if path.is_symlink():
                raise ValueError(f"Link refused: {path}")
            if path.is_dir():
                continue
            if not path.is_file():
                raise ValueError(f"Not a regular file: {path}")
            digest = hashlib.sha256()
            with path.open("rb") as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(block)
            files[path.relative_to(root).as_posix()] = [path.stat().st_size, digest.hexdigest()]
    if not files:
        raise ValueError("Empty cache")
    return files


def raise_error(error):
    raise error


def compare(expected, actual):
    return {"missing": sorted(expected.keys() - actual.keys()),
            "extra": sorted(actual.keys() - expected.keys()),
            "changed": sorted(k for k in actual.keys() & expected.keys()
                              if actual[k] != expected[k])}


def publish(source, destination, expected, version=None):
    target = destination.resolve()
    if (destination.is_symlink() or target.exists() or target.is_relative_to(source.resolve())
            or any((p / ".git").exists() for p in target.parents)
            or target.is_relative_to(Path(__file__).resolve().parents[1])):
        raise ValueError("Choose a new directory outside the source and Git repository")
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target.parent) as tmp:
        staged = Path(tmp, "stage")
        data = staged if version is None else staged / "data"
        shutil.copytree(source, data, symlinks=True)
        if inventory(data) != expected:
            raise ValueError("Snapshot changed or damaged")
        if version is not None:
            manifest = dict(schema=1, version=version, files=expected)
            (staged / "manifest.json").write_text(json.dumps(manifest, sort_keys=True))
        staged.rename(target)


def run(action, cache, snapshot, version=None):
    if action == "snapshot":
        if not version:
            raise ValueError("Supply --version")
        files = inventory(cache)
        publish(cache, snapshot, files, version)
    else:
        manifest = json.loads((snapshot / "manifest.json").read_text())
        if manifest["schema"] != 1 or (version and version != manifest["version"]):
            raise ValueError("Incompatible cache version")
        files = manifest["files"]
        version = manifest["version"]
        if action == "verify":
            diff = compare(files, inventory(cache))
            if any(diff.values()):
                raise ValueError(json.dumps(diff))
        else:
            publish(snapshot / "data", cache, files)
    return dict(version=version, count=len(files), bytes=sum(v[0] for v in files.values()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=["snapshot", "verify", "restore"])
    parser.add_argument("cache", type=Path)
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("--version")
    try:
        print(json.dumps(run(**vars(parser.parse_args()))))
    except (OSError, ValueError, KeyError, TypeError, IndexError) as error:
        parser.error(str(error))
