#!/usr/bin/env bash
# Lance ou reprend une session Freepi pour une tâche (worktree agent/<tache>).
set -euo pipefail
here=$(git -C "$(dirname "$0")/.." rev-parse --show-toplevel)
# Le worktree principal est toujours le premier de la liste, même si le script
# est lancé depuis un worktree de tâche.
root=$(git -C "$here" worktree list --porcelain | sed -n '1s/^worktree //p')
cd "$root"

usage() {
  cat <<'USAGE'
Usage: bash tools/session.sh <tache> [--resume] [--ro]
       bash tools/session.sh board
  <tache>    crée le worktree agent/<tache> si besoin, puis ouvre Freepi dedans
  --resume   reprend la dernière session Freepi du dossier (--continue)
  --ro       session lecture seule dans le dépôt principal (aucun worktree)
  board      affiche le tableau, l'état des worktrees et les conflits
USAGE
}

if (( $# == 0 )); then usage >&2; exit 2; fi
if [[ $1 == board ]]; then
  # La file UI dépasse 80 lignes. Inclure aussi les réservations antérieures.
  sed '/^## Décisions d.orchestration/q' docs/progress/board.md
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
  set -- npx -y free-pi-cli@latest
  echo "Session lecture seule pour la tâche $name (aucune écriture)."
else
  dir="$root-agents/$name"
  # Pas de grep -q ici : avec pipefail, grep -q ferme le tube et git meurt en
  # SIGPIPE (141), ce qui fait croire que le worktree n'existe pas.
  if ! git -C "$root" worktree list --porcelain | grep -Fx "worktree $dir" >/dev/null; then
    bash tools/agent.sh start "$name" >/dev/null
  fi
  set -- bash tools/agent.sh env npx -y free-pi-cli@latest
  echo "Agent $name — worktree $dir"
  if (( ! resume )); then
    fiche="docs/progress/tasks/$name.md"
    if [[ -f "$dir/$fiche" ]]; then
      echo "Lis docs/prompts/worker.md, docs/progress/board.md et $fiche."
    else
      echo "Lis docs/prompts/worker.md et retrouve ta fiche dans docs/progress/board.md."
    fi
  fi
fi

cd "$dir"
if (( resume )); then
  exec "$@" --continue
else
  exec "$@" --new
fi
