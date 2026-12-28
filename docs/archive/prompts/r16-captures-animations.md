# Prompt agent — R16 « Captures de référence des animations et dialogues »

Tu es l'agent de la tâche R16 (worktree `agent/captures-animations`), sous la
coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/r16-captures-animations.md`, `docs/progress/board.md`,
`research/57-captures-originales.md`, `research/28-mini-jeux-dino.md`,
`docs/design/inventaire-captures.md`, `tools/orig_capture.py`.

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Contexte (propriétaire, 26 déc. 2026) : le jeu original tourne dans Waydroid
(`class:Waydroid`, ~1168×730, bureau 3) ; l'APK est moddé (XP × 100, dépenser
une ressource la fait gagner), la session Android est rootée avec
GameGuardian ; tu peux naviguer, acheter, cliquer et capturer librement.
Seule règle : aucun contenu propriétaire dans le dépôt (sorties dans
`~/iav-validation/orig/`).

Exécute uniquement R16 d'après la fiche :

- avec `tools/orig_capture.py` (lis d'abord `research/57-captures-originales.md`),
  capture et filme les séquences : dialogue de quête à étapes + popup ; tuto
  de mini-jeu (Kung Fu Scrat, Sid's Egg Rescue) si atteignable ; Dino World
  (entrée, dialogues de Buck, animation de Buck qui casse la glace si
  rejouable) ; bateau pirate (état, animation/son si rejouable) ; nurserie
  (nid vide → œuf → bébé prêt) ; menu mini-jeux ;
- pour chaque séquence : captures PNG et vidéo dans `~/iav-validation/orig/`,
  déclencheur observé, écran, sons si vérifiables (sinon « à confirmer »),
  limite ; n'invente rien ; si une animation n'est pas rejouable dans l'état
  actuel, décris précisément l'état/action/niveau requis ;
- rédige `research/59-captures-animations.md` (synthèse, provenance,
  confiance, chemins locaux) et `docs/progress/captures-animations.md` ;
- restaure le bureau et le curseur à la fin.

Périmètre et interdits : voir la fiche. Ne touche jamais au code Rust, à
`crates/`, `Cargo.*`, `AGENTS.md`, `PROGRESS.md`, `docs/progress/board.md`,
`.github/`, `tools/check.sh`, aux assets, sauvegardes ou secrets du dépôt.

Tests : `bash tools/agent.sh env python3 -m unittest
tools/test_infra_orig_capture.py` puis `bash tools/agent.sh env ./dev agent
check`. Commits courts. Termine par `./dev agent finish` et donne le SHA
complet, les chemins et les tests exécutés.
