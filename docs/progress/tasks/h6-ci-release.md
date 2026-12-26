# H6 — Workflow de release GitHub (Linux + Android)

- **Identifiant** : H6 (worktree `agent/ci-release`)
- **Objectif** : ajouter un workflow de release qui construit les artefacts
  Linux et Android vérifiés, publie les paquets sans aucun asset propriétaire
  et documente le processus.
- **Priorité** : P1
- **Dépendances** : L4, H5 (fusionnés).
- **Fichiers autorisés** : `.github/workflows/**`, `docs/release.md`,
  `docs/progress/ci-release.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : workflow valide, artefacts reproductibles, aucune
  ressource propriétaire dans les artefacts.
- **Tests** : `bash tools/check.sh` ; `./dev agent check`.
- **Livrables** : workflow + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
