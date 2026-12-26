#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if git ls-files | grep -Ei '(^|/)(local-assets|saves|iav-cache|iav-extracted)/|\.(apk|obb|dex|amz|mpc|pack|bin|lang|wav|reborn.json)$'; then
  echo 'Unexpected local game data in Git' >&2
  exit 1
fi
# Existing workspace has formatting debt. Enforce new infrastructure modules.
for file in crates/reborn-app/src/{diagnostics,transaction,mods}.rs; do
  if [[ -f "$file" ]]; then rustfmt --edition 2021 --check "$file"; fi
done
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked
if compgen -G "tools/test_infra*.py" >/dev/null; then
python3 -m unittest discover -s tools -p 'test_infra*.py'
fi
