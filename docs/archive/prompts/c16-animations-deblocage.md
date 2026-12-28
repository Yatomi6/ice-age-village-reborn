# Prompt agent — C16 « Animations scénarisées de déblocage »

Tu es l'agent de la tâche C16 (worktree `agent/animations-deblocage`), sous
la coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/prompts/worker.md`,
`docs/prompts/c16-animations-deblocage.md`,
`docs/progress/tasks/c16-animations-deblocage.md`, `docs/progress/board.md`,
`research/28-mini-jeux-dino.md`, `research/30-interface-1to1.md`,
`research/34-audio-jeu.md`, `research/10-ghidra-element-tables.md`.

Vérifie `git status -sb` et `./dev agent conflicts --mine`. Aucune autre
session Ghidra ne doit tourner : `/tmp/ghidra_proj` en `-readOnly`, base
d'image `0x100000`.

Exécute uniquement C16 d'après la fiche : retrouver dans Ghidra et les BSPRITE
du cache local les sprites, animations, sons et dialogues des animations de
déblocage — Buck qui casse la glace vers Dino World (niveau 25/35,
`DINO_WORLD*`, `FUN_00526f88`, `Dialog_DinoWorld*`, `MessageToDinoWorld`) et
le bateau pirate (niveau 11, `PIRATE_SHIP`, Sid's Egg Rescue, kind 51) — puis
les brancher dans le client au bon déclencheur. Documente provenance et
confiance dans `research/56-animations-deblocage.md`, consigne résultats,
commandes, tests et limites dans `docs/progress/animations-deblocage.md`.
N'invente aucune animation ni valeur ; si un élément n'est pas retrouvé,
écris-le explicitement.

Périmètre et interdits : voir la fiche. Ne touche jamais `AGENTS.md`,
`PROGRESS.md`, `Cargo.*` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, `docs/progress/board.md`, assets, sauvegardes, secrets.

Tests : `bash tools/agent.sh env cargo test -p reborn-app --locked` puis
`bash tools/agent.sh env ./dev agent check`. Commits courts. Termine par
`./dev agent finish` et donne le SHA complet, les chemins et les tests
exécutés.
