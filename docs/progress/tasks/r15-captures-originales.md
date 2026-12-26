# R15 — Harnais de captures du jeu original (Waydroid)

- **Identifiant** : R15 (worktree `agent/captures-originales`)
- **Objectif** : donner aux agents un moyen fiable de capturer et de piloter
  le jeu original qui tourne dans Waydroid, sans root ni ADB :
  - outil `tools/orig_capture.py` (stdlib + `evdev`/`grim`/`hyprctl`/`ffmpeg`
    déjà présents) :
    - `info` : lire la fenêtre `Waydroid` (`hyprctl clients -j` : position,
      taille, bureau) et l'état de l'écran ;
    - `shot <sortie.png>` : basculer sur le bureau de la fenêtre Waydroid
      (`hyprctl dispatch 'hl.dsp.focus({ workspace = "<n>" })'` — Hyprland
      0.56.2 en config Lua ; la syntaxe `workspace 3` échoue), capturer la
      zone de la fenêtre avec `grim`, puis **revenir au bureau d'origine** ;
    - `record <sortie> --duration N --fps F` : série de `grim` vers
      `~/iav-validation/orig/...` (PNG) et assemblage `ffmpeg` en MP4/GIF
      (frames conservées pour l'analyse) ;
    - `click X Y` / `move X Y` / `key <touche>` : souris/clavier virtuels
      uinput absolu (0..1919 × 0..1079, aides hors dépôt
      `/tmp/v11_mouse.py` et `/tmp/v11_helpers.sh` si présents), avec garde :
      vérifier la fenêtre Waydroid active, la position du curseur
      (`hyprctl cursorpos`), restaurer le curseur et le bureau ;
    - options `--dry-run` pour afficher les commandes sans rien envoyer ;
  - tests synthétiques sans écran (`tools/test_infra_orig_capture.py`) :
    géométrie, construction des commandes, garde de bureau, refus si la
    fenêtre Waydroid est absente ;
  - documentation `research/57-captures-originales.md` : procédure, limites,
    règles de prudence (profil « Yatomi » niveau 36 : Dino World et bateau
    pirate débloqués ; données de l'appli
    `~/.local/share/waydroid/data/data/com.gameloft.android.ANMP.GloftIAHM`
    en uid 10148 mode 700 → pas d'injection de sauvegarde sans root/ADB ;
    **ne jamais réinitialiser la sauvegarde, ne pas acheter/dépenser** ;
    navigation et captures seulement) et note
    `docs/progress/captures-originales.md`.
- **Priorité** : P1 (utile à C8, C14, C15, C16 et aux validations)
- **Dépendances** : aucune (n'utilise pas `main.rs`).
- **Fichiers autorisés** : `tools/orig_capture.py` (nouveau),
  `tools/test_infra_orig_capture.py` (nouveau),
  `research/57-captures-originales.md` (nouveau),
  `docs/progress/captures-originales.md` (nouveau). Sorties locales
  uniquement dans `~/iav-validation/orig/` (hors dépôt).
- **Fichiers interdits** : code Rust, `crates/`, `Cargo.*`, `AGENTS.md`,
  `PROGRESS.md`, `docs/progress/board.md`, `.github/`, `tools/check.sh`,
  assets, sauvegardes, secrets, captures propriétaires dans le dépôt.
- **Critère de fin** : `python3 tools/orig_capture.py info` et `shot` testés
  une fois sur la fenêtre réelle (sortie dans `/tmp` ou `~/iav-validation/orig/`),
  `click`/`move` vérifiés par `hyprctl cursorpos` sans clic dans le jeu,
  tests synthétiques verts, `./dev agent check` vert, `./dev agent finish` et
  SHA complet.
