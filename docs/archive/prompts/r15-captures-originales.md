# Prompt agent — R15 « Harnais de captures du jeu original »

Tu es l'agent de la tâche R15 (worktree `agent/captures-originales`), sous la
coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/r15-captures-originales.md`, `docs/progress/board.md`,
`research/52-validation-post-r9.md` (§ méthode uinput/grim),
`docs/validation/README.md`.

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Contexte vérifié par l'orchestrateur (26 déc. 2026) :
- le jeu original tourne dans Waydroid, fenêtre Hyprland `class:Waydroid`
  (environ 1168×730, bureau 3) ;
- Hyprland 0.56.2 est en config Lua : basculer de bureau avec
  `hyprctl dispatch 'hl.dsp.focus({ workspace = "3" })'` (la syntaxe
  `workspace 3` échoue) ; capturer avec `grim` ; puis revenir au bureau
  d'origine ;
- `/dev/uinput` est accessible à l'utilisateur, `python3 -c "import evdev"`
  fonctionne, `ffmpeg` et `grim` sont installés ; aides de la passe V11 dans
  `/tmp/v11_mouse.py` et `/tmp/v11_helpers.sh` si elles existent encore ;
- l'APK dans Waydroid est **moddé** (XP × 100 ; dépenser une ressource la
  fait gagner), la session Android est **rootée** avec GameGuardian si besoin
  ; le propriétaire autorise les agents à naviguer, acheter, cliquer et
  capturer librement dans cette session. Les données de l'appli côté hôte
  sont en uid 10148 (mode 700) : pour y accéder, passer par la session Android
  rootée/GameGuardian et le documenter.
- le profil en cours (« Yatomi », niveau 36) a déjà Dino World et le bateau
  pirate débloqués.

Exécute uniquement R15 d'après la fiche : `tools/orig_capture.py` (info,
shot, record, move, click, key, `--dry-run`), garde de bureau et de fenêtre,
retour au bureau d'origine, tests synthétiques
`tools/test_infra_orig_capture.py`, doc `research/57-captures-originales.md`
et note `docs/progress/captures-originales.md`.

Tu peux cliquer et acheter dans la session de jeu (mod : dépenser fait
_gagner_). Le seul interdit : aucun contenu propriétaire dans le dépôt —
captures, vidéos, sons, textes et saves restent dans `/tmp` ou
`~/iav-validation/orig/` (hors dépôt). Ne touche jamais au code Rust, à
`crates/`, `Cargo.*`, `AGENTS.md`, `PROGRESS.md`, `docs/progress/board.md`,
`.github/`, `tools/check.sh`, aux assets, sauvegardes ou secrets du dépôt.

Tests : `bash tools/agent.sh env python3 -m unittest
tools/test_infra_orig_capture.py`, un essai réel `info` + `shot` sur la
fenêtre Waydroid, puis `bash tools/agent.sh env ./dev agent check`. Commits
courts. Termine par `./dev agent finish` et donne le SHA complet, les chemins
et les tests exécutés.
