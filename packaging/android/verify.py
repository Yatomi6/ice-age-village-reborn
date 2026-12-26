"""Inspect the signed artifact, independent of the build directory."""
import hashlib
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import zipfile

apk, nm = sys.argv[1:]
callbacks = ("activityOnCreate activityOnResume activityOnPause activityOnDestroy "
             "surfaceOnSurfaceCreated surfaceOnSurfaceDestroyed surfaceOnSurfaceChanged "
             "surfaceOnKeyDown surfaceOnKeyUp surfaceOnCharacter surfaceOnTouch")
libraries = {
    "lib/arm64-v8a/libreborn_app.so": {"quad_main", "JNI_OnLoad"} |
        {"Java_quad_1native_QuadNative_" + name for name in callbacks.split()},
    "lib/arm64-v8a/libreborn_import.so": {"Java_org_reborn_app_Launcher_importPrivate"},
}
with zipfile.ZipFile(apk) as archive, tempfile.TemporaryDirectory() as tmp:
    names = archive.namelist()
    required = {"AndroidManifest.xml", "classes.dex", *libraries}
    if not required.issubset(names) or len(names) != len(set(names)):
        raise SystemExit("Missing or duplicate APK entries")
    if set(names) - required - {"resources.arsc"} or archive.testzip():
        raise SystemExit("Unexpected or corrupt APK entries")
    dex = archive.read("classes.dex")
    for cls in ("org/reborn/app/Launcher", "org/reborn/app/PrivateHome",
                "org/reborn/app/MainActivity", "quad_native/QuadNative"):
        if not dex.startswith(b"dex\n") or f"L{cls};".encode() not in dex:
            raise SystemExit(f"Missing DEX class descriptor: {cls}")
    for name, symbols in libraries.items():
        data = archive.read(name)
        if data[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<HH", data, 16) != (3, 183):
            raise SystemExit(f"Expected ELF64 AArch64 shared object: {name}")
        path = Path(tmp) / Path(name).name
        path.write_bytes(data)
        exports = subprocess.check_output(
            [nm, "-D", "--defined-only", "--just-symbol-name", path], text=True)
        missing = symbols - set(exports.splitlines())
        if missing:
            raise SystemExit(f"{name} missing exports: {sorted(missing)}")
print("ARM64 client, importer and JNI verified. SHA-256", hashlib.sha256(Path(apk).read_bytes()).hexdigest())
