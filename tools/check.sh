#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 tools/infra/guard.py
python3 tools/infra/links.py
# Existing workspace has formatting debt. Enforce new infrastructure modules.
for file in crates/reborn-app/src/{diagnostics,transaction,mods,mutations,debug_menu}.rs; do
  if [[ -f "$file" ]]; then rustfmt --edition 2021 --check "$file"; fi
done
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked
python3 -m unittest discover -s tools -p 'test_infra*.py'
