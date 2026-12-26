# Prompt agent — R14 « Compléments de spécification UI Reborn »

Tu es l'agent de la tâche R14 (worktree `agent/spec-ui-ecrans`), sous la
coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `docs/prompts/worker.md`, `docs/progress/tasks/r14-spec-ui-ecrans.md`,
`docs/design/ui-reborn.md`, `docs/design/inventaire-captures.md`,
`docs/progress/tasks/c5-menu-pause.md` à `c13-minijeux-reborn.md` (fiches UI).

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Exécute uniquement R14 :

- analyse les captures de `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`
  (hors worktree, lecture seule ; mesure en Python si besoin ; ne rien copier
  dans le dépôt) ;
- rédige `docs/design/ui-reborn-ecrans.md` : pour chaque écran secondaire
  (boutique, inventaire, collections, nurserie/élevage, carte/social,
  mini-jeux et résultat, pause/options/langue/aide, VIP/IAP/bonus, statut/
  nom/dialogue) — zones en % de la zone utile, tailles relatives, tokens de
  palette, hiérarchie/z-order, états (normal, survol, appui, focus, inactif),
  clavier et souris, écrans/états non couverts marqués « à confirmer » ;
- aucune valeur de gameplay inventée ; provenance (capture ou décision de
  design) et confiance notées ;
- consigne résultat, captures utilisées, limites dans
  `docs/progress/spec-ui-ecrans.md`.

Périmètre autorisé : `docs/design/ui-reborn-ecrans.md` et
`docs/progress/spec-ui-ecrans.md`. Ne touche jamais au code, `crates/`,
`Cargo.*`, `AGENTS.md`, `PROGRESS.md`, `docs/progress/board.md`, `.github/`,
`tools/check.sh`, assets, sauvegardes ni secrets.

Tests : `bash tools/agent.sh env ./dev agent check` (doit rester vert).
Commits courts. Termine par `./dev agent finish` et donne le SHA complet, les
chemins et les tests exécutés.
