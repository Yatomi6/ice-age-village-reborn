#!/usr/bin/env bash
# Test a candidate merge in isolation, then fast-forward a clean main.
set -euo pipefail
name=${1:?expected task name}
[[ $name =~ ^[a-z0-9][a-z0-9_-]*$ ]] || exit 2
base=$(git rev-parse HEAD)
candidate=$(git rev-parse --verify "refs/heads/agent/$name")
if (( $# > 2 )) || [[ $# -eq 2 && $candidate != "$2" ]]; then
  echo "Expected the full reviewed SHA. Branch differs or extra arguments supplied." >&2
  exit 1
fi
verify_base(){
  [[ $(git branch --show-current) == main && $(git rev-parse HEAD) == "$base" &&
     $(git rev-parse "refs/heads/agent/$name") == "$candidate" && -z $(git status --porcelain) ]] ||
     { echo 'Expected clean main and unchanged branches' >&2; exit 1; }
}
verify_base
if git merge-base --is-ancestor "$candidate" HEAD; then echo 'Already integrated'; exit 0; fi
tmp=$(mktemp -d)
git worktree add --detach "$tmp/test" "$base"
cleanup(){
  git worktree remove --force "$tmp/test"
  rmdir "$tmp"
}
trap cleanup EXIT
(
  cd "$tmp/test"
  export CARGO_TARGET_DIR="$PWD/target"
  git merge --no-ff -m "Intègre agent/$name" "$candidate"
  bash tools/check.sh
  [[ -z $(git status --porcelain) ]]
)
verify_base
git merge --ff-only "$(git -C "$tmp/test" rev-parse HEAD)"
