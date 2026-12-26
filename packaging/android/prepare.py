"""Generate two cdylib targets outside the checkout, keeping Cargo.lock intact."""
import json
from pathlib import Path
import shutil
import subprocess
import sys

out = Path(sys.argv[1])
src = Path(__file__).parent
for name in ("Cargo.toml", "Cargo.lock"):
    shutil.copyfile(name, out / name)
for manifest in Path("crates").glob("*/Cargo.toml"):
    dest = out / manifest.parent
    shutil.copytree(manifest.parent / "src", dest / "src")
    shutil.copyfile(manifest, dest / "Cargo.toml")
    if manifest.parent.name in ("reborn-app", "reborn-import"):
        with (dest / "Cargo.toml").open("a") as f:
            f.write('\n[lib]\npath = "src/android_lib.rs"\ncrate-type = ["cdylib"]\n')
        with (dest / "src/android_lib.rs").open("w") as f:
            f.write((dest / "src/main.rs").read_text())
            f.write('\n')
            f.write((src / (manifest.parent.name + ".rs")).read_text())

metadata = subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", "aarch64-linux-android",
])
[quad] = [Path(p["manifest_path"]).parent for p in json.loads(metadata)["packages"]
          if p["name"] == "miniquad"]
shutil.copyfile(quad / "java/QuadNative.java", out / "QuadNative.java")
activity = (quad / "java/MainActivity.java").read_text()
(out / "MainActivity.java").write_text(
    activity.replace("TARGET_PACKAGE_NAME", "org.reborn.app")
    .replace("LIBRARY_NAME", "reborn_app"))
