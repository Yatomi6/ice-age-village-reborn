# C9 — Socle UI Reborn + HUD du village

- **Identifiant** : C9 (worktree `agent/hud-reborn`)
- **Objectif** : poser le socle de l'UI Reborn et refaire le HUD du village
  d'après les captures originales (capture 1 `screenshot-2026-12-26_22-03-58…`
  et suivantes) :
  - créer un module dédié `crates/reborn-app/src/ui_reborn.rs` (thème,
    couleurs, métriques, helpers panneau/bouton/onglet/grille/toast/focus) à
    partir de `docs/design/ui-reborn.md` — **sans** dépendance à un pixel-diff ;
  - HUD village : barre haute (niveau, nom du village, badge VIP, avatar,
    pièces + bouton `+`, glands + bouton `+`), bouton `GOALS` avec badge de
    notification, bouton `STUFF`, boutons d'action du village, boutons de
    zoom/plein écran, indicateurs de collecte ;
  - réserver la zone du pied de page (niveau/XP) hors des boutons d'action ;
  - libellés issus `.LANG`/tables locales (aucun texte en dur non localisé,
    aucun marqueur `[x]`), valeurs de gameplay inchangées (data-driven) ;
  - conserver les raccourcis clavier existants (`M`, `H`, `V`, `E`, `B`, `K`,
    `F6`, `Échap`) et la souris ; ajouter survol/appui/focus, curseur adapté ;
  - tests unitaires de layout/HUD (positions dans les bornes 1280×720 et
    938×522, présence des libellés, absence de texte brut) sans cache réel.
- **Priorité** : P0
- **Dépendances** : C1 intégrée (même fichier `main.rs`), R12 (design system)
  idéalement intégrée ; sinon lire directement les captures.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_reborn.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  tests de `crates/reborn-app/`, `docs/progress/hud-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets, cache utilisateur.
- **Critères de réussite** : HUD lisible et cliquable aux deux résolutions ;
  aucun chevauchement ; raccourcis inchangés ; tests verts ; suite verte.
- **Tests** : `bash tools/agent.sh env cargo test -p reborn-app --locked` puis
  `./dev agent check`.
- **Livrables** : module + HUD branché + tests + note
  `docs/progress/hud-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
