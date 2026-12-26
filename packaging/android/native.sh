#!/usr/bin/env bash
set -euo pipefail
out=$1
llvm=$2
python3 packaging/android/prepare.py "$out"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$llvm/aarch64-linux-android26-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C strip=symbols"
target=${CARGO_TARGET_DIR:-"$PWD/target"}
cargo build --manifest-path "$out/Cargo.toml" --locked --target-dir "$target" \
  --target aarch64-linux-android --release --lib -p reborn-app -p reborn-import
mkdir -p "$out/lib/arm64-v8a"
cp "$target"/aarch64-linux-android/release/libreborn_{app,import}.so "$out/lib/arm64-v8a/"
