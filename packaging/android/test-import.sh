#!/usr/bin/env bash
set -euo pipefail
out=$(mktemp -d "$HOME/reborn-test.XXXXXX")
trap 'rm -rf "$out"' EXIT
python3 packaging/android/prepare.py "$out"
javac --release 11 -d "$out" packaging/android/{Members,TestImport}.java
mkdir "$out/private"
java -cp "$out" org.reborn.app.TestImport "${1:?local APK required}" "$out/private"
TEST_HOME="$out/private" cargo test --locked --manifest-path "$out/Cargo.toml" \
  -p reborn-import --lib private_cache -- --nocapture
test -s "$out/private/iav-cache/index.json"
