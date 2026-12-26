#!/usr/bin/env bash
# Lance ou reprend une session Freepi pour une tâche (worktree agent/<tache>).
set -euo pipefail
root=$(git -C "$(dirname "$0")/.." rev-parse --show-toplevel)
cd "$root"

usage() {
  cat <<'EOF'
Usage: bash tools/session.sh <tache> [--resume] [--ro]
       bash tools/session.sh board
  <tache>    crée le worktree agent/<tache> si besoin, puis ouvre Freepi dedans
  --resume   reprend la dernière session Freepi du dossier (--continue)
  --ro       session lecture seule dans le dépôt principal (aucun worktree)
  board      affiche le tableau, l'état des worktrees et les conflits
EOF
}

if (( $# == 0 )); then usage >&2; exit 2; fi
if [[ $1 == board ]]; then
  sed -n '1,80p' docs/progress/board.md
  echo
  bash tools/agent.sh status
  bash tools/agent.sh conflicts
  exit 0
fi

name=$1; shift
[[ "$name" =~ ^[a-z0-9][a-z0-9_-]*$ ]] || { echo "Nom de tâche invalide" >&2; exit 2; }
resume=0; readonly=0
for arg in "$@"; do
  case "$arg" in
    --resume) resume=1 ;;
    --ro) readonly=1 ;;
    *) echo "Option inconnue: $arg" >&2; usage >&2; exit 2 ;;
  esac
done

if (( readonly )); then
  dir=$root
  set -- npx -y free-pi-cli@latest --name "ro-$name"
else
  dir="$root-agents/$name"
  if ! git -C "$root" worktree list --porcelain | grep -qx "worktree $dir"; then
    bash tools/agent.sh start "$name" >/dev/null
  fi
  set -- bash tools/agent.sh env npx -y free-pi-cli@latest --name "$name"
fi

cd "$dir"
if (( resume )); then
  exec "$@" --continue
fi
prompt="Tu es l'agent de la tâche $name. Lis docs/prompts/worker.md, docs/progress/board.md et docs/progress/tasks/ (fiche correspondante), puis exécute la tâche dans son périmètre."
if (( readonly )); then
  prompt="Session lecture seule (aucune écriture) pour la tâche $name. Lis docs/orchestration.md et docs/progress/board.md puis effectue l'analyse demandée sans modifier de fichier."
fi
exec "$@" -- "$prompt"
