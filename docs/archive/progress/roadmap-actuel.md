# Tâche D10 — Actualiser ROADMAP.md

- Base : branche `agent/roadmap-actuel` (worktree dédié).
- Périmètre : `ROADMAP.md` uniquement (+ cette note).
- Décisions : réécriture alignée sur l'état du 26 décembre 2026 — dépôt public,
  aucun contenu propriétaire versionné, direction **UI Reborn** (interface
  reconstruite à partir des 28 captures, pixel 1:1 non bloquant, gameplay
  data-driven), état réel des phases 0 à 7, renvois vers `docs/progress/board.md`,
  `PROGRESS.md` et `docs/design/ui-reborn.md`. Affirmations retirées : « dépôt
  privé », « prototype Linux en pause », « UI 1:1 pixel bloquante », « prochaine
  étape » obsolètes.
- Tests : `bash tools/agent.sh env ./dev agent check` → vert (build, tests Rust, Clippy avec avertissements préexistants, 53 tests Python, liens Markdown et garde-fous OK).
- Limites : document seul, aucun code touché ; aucun test applicatif requis.
- Prochaine vérification : relecture de l'intégrateur avant fusion sur `main`.
