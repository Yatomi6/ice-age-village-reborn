"""Local development reports. All generated outputs stay outside version control."""
from ctypes.util import find_library
import json
import os
import shutil
import subprocess as sp
import sys
import time
from pathlib import Path

HOME = Path.home()
DIST = Path("dist")
CACHE = HOME / "iav-cache"
SAVE = Path(os.getenv("REBORN_SAVE", HOME / "iav-save/IceAgeMap"))


def output(*args):
    return sp.check_output(args, text=True).strip()


def doctor():
    required = {key: bool(shutil.which(key)) for key in ["git", "cargo", "rustc", "rustfmt", "cargo-clippy", "cc"]}
    required.update({lib: bool(find_library(lib)) for lib in ("asound", "X11", "Xi", "GL")})
    optional = {"textures": any((CACHE / "textures").glob("*.png")),
                "profile writable": os.access(SAVE.parent if SAVE.parent.exists() else SAVE.parent.parent, os.W_OK),
                "display": bool(os.getenv("DISPLAY") or os.getenv("WAYLAND_DISPLAY"))}
    sdk = Path(os.getenv("ANDROID_HOME") or os.getenv("ANDROID_SDK_ROOT") or HOME / "android-sdk")
    for item in ["build-tools/34.0.0/aapt2", "platforms/android-33/android.jar",
                 "ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang"]:
        optional[item] = (sdk / item).is_file()
    for item in ["java", "javac", "zip", "makepkg"]:
        optional[item] = bool(shutil.which(item))
    if shutil.which("rustup"):
        optional["Rust ARM64"] = "aarch64-linux-android" in output("rustup", "target", "list", "--installed")
    for label, ok in {**required, **optional}.items():
        print("OK  " if ok else "FAIL" if label in required else "WARN", label)
    if not all(required.values()):
        return 1
    sp.run(["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"], stdout=sp.DEVNULL, check=True)
    print("Check worktree overlaps separately with ./dev agent conflicts")
    return 0


def docs():
    sp.run(["cargo", "doc", "--workspace", "--locked", "--no-deps"], check=True)
    packages = json.loads(output("cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"))["packages"]
    lines = ["# Workspace", "", "```mermaid", "graph TD"]
    for package in sorted(packages, key=lambda p: p["name"]):
        lines.append("    " + package["name"])
        for dep in package["dependencies"]:
            if dep.get("path"):
                lines.append(f'    {package["name"]} --> {dep["name"]}')
    lines.append("```")
    for package in packages:
        lines.extend(["", "## " + package["name"], package["description"] or ""])
    (DIST / "architecture.md").write_text("\n".join(lines) + "\n")


def changelog(base=None):
    if base:
        base = output("git", "rev-parse", "--verify", "--end-of-options", base + "^{commit}")
    else:
        tags = output("git", "tag", "--merged", "HEAD", "--sort=-version:refname", "-l", "v*")
        base = next((t for t in tags.splitlines() if output("git", "rev-list", "-1", t) != output("git", "rev-parse", "HEAD")), "")
    log = output("git", "log", "--no-merges", "--format=- %s (%h)", f"{base}..HEAD" if base else "HEAD", "--")
    (DIST / "CHANGELOG.md").write_text("# " + output("git", "describe", "--always", "--tags") + "\n\n" + log + "\n")


def game_args(args):
    """Transmet le cache en première position, même avec le seul --xp."""
    positions = [i for i, arg in enumerate(args) if arg == "--xp" or arg.startswith("--xp=")]
    if not positions:
        return args
    if len(positions) != 1:
        raise SystemExit("Une seule option --xp est acceptée")
    i = positions[0]
    _, sep, value = args[i].partition("=")
    if not sep:
        value = args[i + 1] if i + 1 < len(args) else ""
    try:
        multiplier = int(value)
    except ValueError:
        multiplier = 0
    if not value.isascii() or not value.isdecimal() or not 0 < multiplier < 2**64:
        raise SystemExit("--xp attend un entier strictement positif sur 64 bits")
    other = args[:i] + args[i + (1 if sep else 2):]
    if not other or other[0].startswith("-"):
        other.insert(0, str(CACHE))
    return [*other, "--xp", str(multiplier)]


def run(args):
    args = game_args(args)
    sp.run(["cargo", "build", "--locked", "-p", "reborn-app"], check=True)
    env = dict(os.environ, RUST_BACKTRACE="1")
    env.setdefault("REBORN_LOG_FILE", str(DIST.resolve() / "client.log"))
    process = sp.Popen(["target/debug/reborn-app", *args], env=env, stderr=sp.PIPE)
    from collections import deque
    tail = deque(maxlen=150)
    for line in process.stderr:
        sys.stderr.buffer.write(line)
        tail.append(line)
    code = process.wait()
    if code:
        path = DIST / f"crash-{time.time_ns()}.log"
        with path.open("xb") as report:
            report.write(f'{output("git", "rev-parse", "HEAD")} {sys.platform} exit={code}\n'.encode())
            report.writelines(tail)
        print(path, file=sys.stderr)
    return code if code >= 0 else 128 - code


def bench(args):
    if "--binary" not in args:
        sp.run(["cargo", "build", "--locked", "--release", "-p", "reborn-app"], check=True)
    if not args or args[0].startswith("-"):
        args.insert(0, str(CACHE))
    data = json.loads(output(sys.executable, "tools/bench.py", *args))
    data.update(commit=output("git", "rev-parse", "HEAD"), timestamp=int(time.time()))
    with (DIST / "bench.jsonl").open("a") as history:
        print(json.dumps(data), file=history)
    print(json.dumps(data))


if __name__ == "__main__":
    DIST.mkdir(exist_ok=True)
    cmd, *args = sys.argv[1:]
    try:
        if cmd in ("run", "bench"):
            sys.exit((run if cmd == "run" else bench)(args))
        sys.exit({"doctor": doctor, "docs": docs, "changelog": changelog}[cmd](*args))
    except (OSError, sp.CalledProcessError) as error:
        sys.exit(str(error))
