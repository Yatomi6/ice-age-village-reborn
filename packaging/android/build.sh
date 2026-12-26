#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
cd "$repo_root"
src=packaging/android
sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}
tools="$sdk/build-tools/34.0.0"
jar="$sdk/platforms/android-33/android.jar"
llvm="$sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin"
output_dir=$(realpath -m -- "${REBORN_ANDROID_OUT_DIR:-$HOME/iav-build/android}")
apk="$output_dir/reborn-arm64.apk"

usage() {
  echo "Usage: bash packaging/android/build.sh [--dry-run|--client-build|--verify [APK]|--help]"
}
verify() {
  "$tools/zipalign" -c 4 "$1"
  "$tools/apksigner" verify --verbose "$1"
  badging=$("$tools/aapt2" dump badging "$1")
  grep -Fq "package: name='org.reborn.app'" <<<"$badging"
  grep -Fq "launchable-activity: name='org.reborn.app.Launcher'" <<<"$badging"
  python3 "$src/verify.py" "$1" "$llvm/llvm-nm"
  bash "$src/device-test.sh" "$1"
}
case "${1:-}" in
  "") ;;
  --help|-h) usage; exit 0 ;;
  --dry-run)
    printf 'Android ARM64 client + importer (no build performed)\n  SDK: %s\n  Output: %s\n  Signing: temporary debug key\n' "$sdk" "$apk"
    exit 0 ;;
  --client-build) ;;
  --verify)
    [[ $# -le 2 ]] || { usage >&2; exit 2; }
    verify "${2:-$apk}"
    exit 0 ;;
  *) usage >&2; exit 2 ;;
esac
[[ $# -le 1 ]] || { usage >&2; exit 2; }
case "$output_dir/" in
  "$repo_root/"*) echo "Output must be outside the repository" >&2; exit 1 ;;
esac
mkdir -p "$output_dir"
out=$(mktemp -d "$output_dir/build.XXXXXX")
trap 'rm -rf "$out"' EXIT
bash "$src/native.sh" "$out" "$llvm"
if [[ ${1:-} == --client-build ]]; then
  echo "Built ARM64 shared libraries under ${CARGO_TARGET_DIR:-target}/aarch64-linux-android/release"
  exit 0
fi
mkdir "$out/classes"
javac --release 11 -parameters -encoding UTF-8 -cp "$jar" -d "$out/classes" \
  "$src"/{Launcher,Members,PrivateHome}.java "$out"/{MainActivity,QuadNative}.java
"$tools/d8" --min-api 26 --lib "$jar" --output "$out" \
  "$out"/classes/{org/reborn/app,quad_native}/*.class
"$tools/aapt2" link -I "$jar" --manifest "$src/AndroidManifest.xml" -o "$out/base.apk"
(cd "$out" && zip -q base.apk classes.dex lib/arm64-v8a/*.so)
"$tools/zipalign" 4 "$out/base.apk" "$out/aligned.apk"
keytool -genkeypair -keystore "$out/debug.jks" -storepass android -keypass android \
  -alias debug -dname CN=Reborn -keyalg RSA -validity 365 >/dev/null
"$tools/apksigner" sign --v1-signing-enabled false --ks "$out/debug.jks" --ks-pass pass:android --out "$out/debug.apk" "$out/aligned.apk"
verify "$out/debug.apk"
mv -T "$out/debug.apk" "$apk"
echo "$apk"
