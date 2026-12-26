# Prompt agent — C15 « Tutoriel de première partie (UI Reborn) »

Tu es l'agent de la tâche C15 (worktree `agent/tutoriel-reborn`), sous la
coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/prompts/worker.md`,
`docs/prompts/c15-tutoriel-reborn.md`,
`docs/progress/tasks/c15-tutoriel-reborn.md`, `docs/progress/board.md`,
`docs/design/ui-reborn.md`, `research/21-savestates-and-breeding.md`,
`research/30-interface-1to1.md`, `research/28-mini-jeux-dino.md`.

Vérifie `git status -sb` et `./dev agent conflicts --mine`. Aucune autre
session Ghidra ne doit tourner : projet `/tmp/ghidra_proj` en lecture seule
(`-readOnly`), base d'image `0x100000`.

Exécute uniquement C15 d'après la fiche : décodage du déclenchement et de
l'ordre des étapes (`TutorialsTutorial_*`, `IceAgeFirstAction`), étapes
guidées dans le client (masque/highlight, texte `.LANG`, suivant/fermer,
sortie propre), premier écran de règles des mini-jeux si sourcé, tests,
`research/55-tutoriel.md` et note `docs/progress/tutoriel-reborn.md` avec
provenance et confiance de chaque valeur. N'invente aucune étape ni valeur.

Captures de référence (lecture seule, rien dans le dépôt) :
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (le tutoriel
n'y figure pas : dire « à confirmer » quand la capture manque).

Périmètre et interdits : voir la fiche. Ne touche jamais `AGENTS.md`,
`PROGRESS.md`, `Cargo.*` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, `docs/progress/board.md`, assets, sauvegardes, secrets.

Tests : `bash tools/agent.sh env cargo test -p reborn-app --locked` puis
`bash tools/agent.sh env ./dev agent check`. Commits courts. Termine par
`./dev agent finish` et donne le SHA complet, les chemins et les tests
exécutés.
