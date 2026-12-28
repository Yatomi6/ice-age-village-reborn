# R20 — Matrice de contrôle visuel captures ↔ écrans UI Reborn

- **Identifiant** : R20 (worktree `agent/controle-captures-ui`) — attribuée à
  FreePi le 27 décembre 2026.
- **Objectif** : outiller le contrôle visuel de l'UI Reborn à partir des
  28 captures originales (hors dépôt, lecture seule) :
  - `tools/ui_capture_matrix.py` (Python stdlib, sans dépendance) : lit le
    dossier de captures (argument ou dossier par défaut hors dépôt), vérifie
    la présence des 28 PNG et produit une matrice
    capture # ↔ écran/famille ↔ module Reborn (`ui_reborn.rs`, `ui_shop.rs`,
    `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `scene_ui.rs`,
    `main.rs`) ↔ raccourci(s) ↔ états/variantes ↔ familles de clés `.LANG` ↔
    statut de couverture ;
  - tests synthétiques `tools/test_infra_capture_matrix.py` (fichiers factices
    hors dépôt, sortie déterministe, cas manquants) ;
  - rapport `docs/design/ui-reborn-controle-captures.md` : tableau lisible +
    checklist de contrôle pour C17 et V13, points « non couverts / à
    confirmer » (options, succès, carte si absente, états survol/appui) ;
  - aucune capture ni asset dans le dépôt ; ne pas inventer de contenu non
    visible sur les captures (se référer à `inventaire-captures.md` et
    marquer le doute).
- **Priorité** : P2
- **Dépendances** : R12/R14/R18 intégrées ; captures hors dépôt.
  **Sans Rust, sans lancement du jeu, sans Ghidra.**
- **Fichiers autorisés** : `tools/ui_capture_matrix.py`,
  `tools/test_infra_capture_matrix.py`,
  `docs/design/ui-reborn-controle-captures.md`,
  `docs/progress/controle-captures-ui.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/**`, `docs/progress/board.md`, autres
  docs/tools, assets, captures, sauvegardes, secrets.
- **Critère de fin** : outil + tests verts, rapport relu, `./dev agent check`
  OK, `./dev agent finish` et SHA complet.
