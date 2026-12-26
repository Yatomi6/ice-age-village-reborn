#!/usr/bin/env bash
# Strict by default. Allow only the documented notice on the current exact dependency.
set -euo pipefail
bash tools/infra/bootstrap.sh deny
if grep -FxA1 'name = "macroquad"' Cargo.lock | grep -Fxq 'version = "0.4.16"'; then
  echo '::warning::Macroquad 0.4.16 — RUSTSEC-2025-0035 remains unresolved. Run ./dev audit to see the full report.'
  cp deny.toml target/ci-deny.toml
  printf '\n[advisories]\nignore = ["RUSTSEC-2025-0035"]\n' >>target/ci-deny.toml
  exec target/tools/cargo-deny --locked --config target/ci-deny.toml check advisories licenses sources
fi
exec target/tools/cargo-deny --locked check advisories licenses sources
