# Prompt agent — C14 « Quêtes, dialogues guidés et popups en UI Reborn »

Tu es l'agent de la tâche C14 (worktree `agent/quetes-dialogues-reborn`), sous
la coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/prompts/worker.md`,
`docs/prompts/c14-quetes-dialogues-reborn.md`,
`docs/progress/tasks/c14-quetes-dialogues-reborn.md`,
`docs/progress/board.md`, `docs/design/ui-reborn.md`,
`docs/design/ui-reborn-ecrans.md` (si intégré), `docs/validation/04-quetes.md`,
`docs/progress/correctifs-clic.md` (formatage `.LANG`, confirmation d'achat),
`research/59-captures-animations.md` (séquence d'introduction et invite tutorielle
observées en jeu via adb ; le dialogue de quête à compteur n'a pas été atteint),
`docs/design/ui-reborn-audit-langues.md` (§6, ligne C14 : chaînes en dur et
clés `.LANG` à câbler), `crates/reborn-app/src/ui_minigames.rs` (C13, intégré,
exemple de module d'écran récent) et `research/58-references-originales.md`
(profil niveau 1 observé en jeu).

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Captures de référence : `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`
(#4 popup de quête, #22–23 dialogue à étapes, #24 confirmation de destination),
lecture seule, ne rien copier dans le dépôt.

Exécute uniquement C14 d'après la fiche : panneau GOALS (liste, détail,
compteurs, récompenses, prérequis), popups de quête, dialogues guidés à
étapes, confirmation de destination, acceptation réelle de la quête active,
sons associés, libellés `.LANG`, aucune valeur inventée (masquer ce qui n'est
pas décodé), tests de layout et de logique, mise à jour de
`docs/validation/04-quetes.md` et note `docs/progress/quetes-dialogues-reborn.md`.

Périmètre et interdits : voir la fiche. Ne touche jamais `AGENTS.md`,
`PROGRESS.md`, `Cargo.*` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, `docs/progress/board.md`, assets, sauvegardes, secrets.

Tests : `bash tools/agent.sh env cargo test -p reborn-app --locked` puis
`bash tools/agent.sh env ./dev agent check`. Commits courts par
responsabilité. Termine par `./dev agent finish` et donne le SHA complet, les
chemins touchés et les tests exécutés.
