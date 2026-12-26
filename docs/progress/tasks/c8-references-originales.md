# C8 — Références originales appariées pour PC-01 (R10)

- **Identifiant** : C8 (worktree `agent/references-originales`)
- **Objectif** : produire des références originales **appariées** (résolution
  identique 1280×720 et 938×522, état de sauvegarde égal) de l'APK possédé, hors
  dépôt dans `~/iav-validation/references/`, et consigner le protocole et les
  limites dans   `research/58-references-originales.md`.
  Sans code, sans modification du client.
- **Priorité** : P0 (débloque PC-01)
- **Dépendances** : aucune (non bloquante, PC-01 remplacé par UI Reborn).
- **Accès jeu original (vérifié le 26 déc. 2026)** : le jeu tourne dans
  Waydroid, fenêtre Hyprland `class:Waydroid` (~1168×730, bureau 3). Pour
  capturer : `hyprctl dispatch 'hl.dsp.focus({ workspace = "3" })'` (Hyprland
  0.56.2 en config Lua ; la syntaxe `workspace 3` échoue), `grim -g "<x>,<y> <w>x<h>"`
  (géométrie via `hyprctl clients -j`), puis revenir au bureau d'origine.
  Entrées uinput disponibles (`evdev`, `/dev/uinput`, aides V11 dans
  `/tmp/v11_helpers.sh` et `/tmp/v11_mouse.py`). Session moddée (XP × 100,
  dépenser = gagner) et rootée/GameGuardian : usage libre. Profil « Yatomi »
  niveau 36. Sorties uniquement dans `~/iav-validation/references/` (hors
  dépôt) ; aucun contenu propriétaire dans le dépôt.
- **Fichiers autorisés** : `research/58-references-originales.md`,
  `docs/progress/references-originales.md`, sorties locales hors dépôt
  `~/iav-validation/references/`.
- **Fichiers interdits** : tout fichier du dépôt autre que les deux notes,
  `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `docs/progress/board.md`, code,
  assets versionnés, sauvegardes, secrets.
- **Critères de réussite** : procédure reproductible documentée et, si l'accès
  est disponible, au moins une paire de captures originales appariées par écran.
- **Tests** : `./dev agent check` (documentaire).
- **Livrables** : notes + captures locales hors dépôt.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
