#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
cd "$repo_root"
usage() {
  echo "Usage: bash packaging/android/build.sh [--dry-run|--client-build|--verify [APK]|--help]"
}
case "${1:-}" in
  "")
    ;;
  --help|-h)
    usage
    exit 0
    ;;
  --dry-run)
    [[ $# == 1 ]] || { usage >&2; exit 2; }
    sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}
    output_dir=${REBORN_ANDROID_OUT_DIR:-"$HOME/iav-build/android"}
    printf 'Android diagnostic APK (no build performed)\n'
    printf '  SDK: %s\n  Rust target: aarch64-linux-android\n' "$sdk"
    printf '  Output: %s/reborn-diagnostic-arm64.apk\n' "$output_dir"
    printf '  Signing: temporary debug key; no release signing\n'
    exit 0
    ;;
  --client-build)
    [[ $# == 1 ]] || { usage >&2; exit 2; }
    sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}
    linker="$sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang"
    [[ -x "$linker" ]] || { echo "Missing executable: $linker. Run ./dev setup android" >&2; exit 1; }
    command -v cargo >/dev/null || { echo "Missing command: cargo" >&2; exit 1; }
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$linker" \
      cargo check --locked --target aarch64-linux-android -p reborn-app
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$linker" \
      cargo build --locked --target aarch64-linux-android -p reborn-app
    printf 'Built reborn-app for Android ARM64; this is an executable, not an APK or JNI library.\n'
    exit 0
    ;;
  --verify)
    [[ $# -le 2 ]] || { usage >&2; exit 2; }
    sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}
    tools="$sdk/build-tools/34.0.0"
    apk=${2:-"${REBORN_ANDROID_OUT_DIR:-$HOME/iav-build/android}/reborn-diagnostic-arm64.apk"}
    [[ -f "$apk" ]] || { echo "APK not found: $apk" >&2; exit 1; }
    for tool in aapt2 zipalign apksigner; do
      [[ -x "$tools/$tool" ]] || { echo "Missing executable: $tools/$tool" >&2; exit 1; }
    done
    "$tools/zipalign" -c -v 4 "$apk"
    "$tools/apksigner" verify --verbose "$apk"
    badging=$("$tools/aapt2" dump badging "$apk")
    grep -Fq "package: name='org.reborn.diagnostic'" <<<"$badging" || {
      echo "Unexpected APK package; expected org.reborn.diagnostic" >&2
      exit 1
    }
    python3 - "$apk" <<'PY'
import hashlib
import struct
import sys
import zipfile

apk = sys.argv[1]
required = {"AndroidManifest.xml", "classes.dex", "lib/arm64-v8a/libprobe.so"}
with zipfile.ZipFile(apk) as archive:
    bad = archive.testzip()
    if bad is not None:
        raise SystemExit(f"Corrupt APK entry: {bad}")
    missing = required - set(archive.namelist())
    if missing:
        raise SystemExit(f"APK missing required entries: {', '.join(sorted(missing))}")
    elf = archive.read("lib/arm64-v8a/libprobe.so")
if len(elf) < 20 or elf[:4] != b"\x7fELF" or elf[4] != 2 or elf[5] != 1:
    raise SystemExit("Native library is not a little-endian ELF64 file")
if struct.unpack_from("<H", elf, 18)[0] != 183:
    raise SystemExit("Native library is not ARM64/AArch64")
with open(apk, "rb") as stream:
    hasher = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        hasher.update(chunk)
    digest = hasher.hexdigest()
print(f"APK contents valid; ARM64 native library verified; SHA-256 {digest}")
PY
    exit 0
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac

sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}
tools="$sdk/build-tools/34.0.0"
jar="$sdk/platforms/android-33/android.jar"
llvm="$sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin"
for command in cargo rustc javac keytool zip; do
  command -v "$command" >/dev/null || { echo "Missing command: $command" >&2; exit 1; }
done
for tool in aapt2 d8 zipalign apksigner; do
  [[ -x "$tools/$tool" ]] || { echo "Missing executable: $tools/$tool. Run ./dev setup android" >&2; exit 1; }
done
for tool in aarch64-linux-android26-clang llvm-nm; do
  [[ -x "$llvm/$tool" ]] || { echo "Missing executable: $llvm/$tool. Run ./dev setup android" >&2; exit 1; }
done
[[ -f "$jar" ]] || { echo "Missing $jar. Run ./dev setup android" >&2; exit 1; }

requested_output=${REBORN_ANDROID_OUT_DIR:-"$HOME/iav-build/android"}
output_dir=$(realpath -m -- "$requested_output")
case "$output_dir/" in
  "$repo_root/"*)
    echo "Android APK output must be outside the repository: $output_dir" >&2
    exit 1
    ;;
esac
mkdir -p "$output_dir"

mkdir -p target
out=$(mktemp -d "$PWD/target/android.XXXXXX")
trap 'rm -rf "$out"' EXIT
src=packaging/android
abi=lib/arm64-v8a
mkdir -p "$out/$abi" "$out/classes"
cargo check --locked --target aarch64-linux-android -p reborn-core
rustc --edition 2021 --target aarch64-linux-android --crate-type cdylib \
  -C linker="$llvm/aarch64-linux-android26-clang" -C link-arg=-Wl,-z,max-page-size=16384 \
  -C opt-level=s -C strip=symbols "$src/probe.rs" -o "$out/$abi/libprobe.so"
javac --release 11 -encoding UTF-8 -cp "$jar" -d "$out/classes" "$src/Probe.java"
"$tools/d8" --min-api 26 --lib "$jar" --output "$out" "$out/classes/org/reborn/diagnostic/Probe.class"
"$tools/aapt2" link -I "$jar" --manifest "$src/AndroidManifest.xml" -o "$out/base.apk"
(cd "$out" && zip -q base.apk classes.dex "$abi/libprobe.so")
"$tools/zipalign" 4 "$out/base.apk" "$out/aligned.apk"
# Ephemeral debug key. Never sign a release with this key.
keytool -genkeypair -keystore "$out/debug.jks" -storepass android -keypass android \
  -alias debug -dname CN=Diagnostic -keyalg RSA -validity 365 >/dev/null
"$tools/apksigner" sign --ks "$out/debug.jks" --ks-pass pass:android --out "$out/debug.apk" "$out/aligned.apk"
"$tools/apksigner" verify --verbose "$out/debug.apk"
"$llvm/llvm-nm" -D "$out/$abi/libprobe.so" | grep 'Java_org_reborn_diagnostic_Probe_bits'
mv "$out/debug.apk" "$output_dir/reborn-diagnostic-arm64.apk"
