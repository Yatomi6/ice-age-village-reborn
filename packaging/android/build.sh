#!/usr/bin/env bash
set -euo pipefail
sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}
tools="$sdk/build-tools/34.0.0"
jar="$sdk/platforms/android-33/android.jar"
llvm="$sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin"
for file in "$tools/aapt2" "$jar" "$llvm/aarch64-linux-android26-clang"; do
  [[ -f "$file" ]] || { echo "Missing $file. Run ./dev setup android" >&2; exit 1; }
done
mkdir -p target dist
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
mv "$out/debug.apk" dist/reborn-diagnostic-arm64.apk
