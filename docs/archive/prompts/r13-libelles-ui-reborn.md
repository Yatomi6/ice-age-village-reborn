# Prompt agent — R13 « Inventaire des libellés `.LANG` de l'UI Reborn »

Tu es l'agent de la tâche R13 (worktree `agent/libelles-ui-reborn`), sous la
coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `docs/prompts/worker.md`, `docs/progress/worker.md` si
présent, `docs/progress/tasks/r13-libelles-ui-reborn.md`,
`docs/design/ui-reborn.md`, `docs/design/inventaire-captures.md`,
`tools/lang_extract.py`, `research/localization-catalog.json`.

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Exécute uniquement R13 :

- écris `tools/ui_reborn_labels.py` (Python stdlib uniquement) : lecture des
  `.LANG` du cache local (`~/iav-cache/lang/`, chemin surchargeable par
  argument) ; inventaire par écran des clés utilisées/prévues avec texte FR
  et EN, clés absentes, textes vides ; sortie Markdown/JSON ; aucun cache
  requis pour les tests (données synthétiques) ;
- rédige `docs/design/ui-reborn-libelles.md` : tableaux par écran (HUD
  village, boutique, inventaire, collections, nurserie, carte/social,
  mini-jeux, pause/options, VIP/IAP, statut/dialogue), provenance des clés
  (blob `.LANG` si trouvée, sinon « à confirmer »), aucune clé inventée
  présentée comme réelle, aucune valeur de gameplay inventée ;
- ajoute `tools/test_infra_ui_labels.py` (tests synthétiques, sans cache
  réel) ;
- consigne résultat, commandes, tests et limites dans
  `docs/progress/libelles-ui-reborn.md`.

Périmètre autorisé : les 4 fichiers listés dans la fiche. Ne touche jamais au
code Rust, `crates/`, `Cargo.*`, `AGENTS.md`, `PROGRESS.md`,
`docs/progress/board.md`, `.github/`, `tools/check.sh`, aux assets, aux
sauvegardes ni aux secrets. Les captures de `screenshots/` (hors worktree)
sont en lecture seule ; ne rien en copier dans le dépôt.

Tests : `bash tools/agent.sh env python3 -m unittest
tools/test_infra_ui_labels.py` puis `bash tools/agent.sh env ./dev agent
check`. Commits courts par responsabilité. Termine par `./dev agent finish`
et donne le SHA complet, les chemins touchés et les tests exécutés.
