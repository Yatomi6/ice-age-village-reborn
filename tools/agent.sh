#!/usr/bin/env bash
# One branch and checkout per task. Never change the caller's checkout.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
case "${1:-}" in
  list) git worktree list ;;
  integrate) exec bash tools/infra/integrate.sh "${@:2}" ;;
  status|conflicts|finish) exec python3 tools/infra/agents.py "$@" ;;
  check) exec bash tools/check.sh ;;
  start)
    name=${2:?expected task name}
    [[ "$name" =~ ^[a-z0-9][a-z0-9_-]*$ ]] || exit 2
    primary=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
    dest="$primary-agents/$name"
    base=$(git rev-parse --verify --end-of-options "${3:-HEAD}^{commit}")
    git worktree add -b "agent/$name" "$dest" "$base"
    printf 'cd %q && bash tools/agent.sh env cargo test --workspace\n' "$dest"
    ;;
  env)
    name=$(git branch --show-current)
    [[ "$name" =~ ^agent/[a-z0-9_-]+$ ]] || { echo "Expected agent/<task>" >&2; exit 2; }
    state="${XDG_STATE_HOME:-$HOME/.local/state}/reborn/$name"
    mkdir -p "$state/saves"
    export REBORN_SAVE="$state/saves/IceAgeMap" REBORN_LOG_FILE="$state/client.log"
    export CARGO_TARGET_DIR="$root/target"
    shift
    (( $# )) || exit 2
    exec "$@"
    ;;
  *) echo 'Usage: bash tools/agent.sh list | status | conflicts [--mine] [--all] | check | finish | integrate <task> [sha] | start <task> [base] | env <command> ...' >&2; exit 2 ;;
esac
