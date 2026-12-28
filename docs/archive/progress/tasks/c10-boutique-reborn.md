# C10 — Boutique, inventaire et collections en UI Reborn

- **Identifiant** : C10 (worktree `agent/boutique-reborn`)
- **Objectif** : refaire les écrans Boutique / Inventaire / Collections avec
  le kit `ui_reborn.rs` d'après les captures originales (captures SHOP :
  onglets Animals / Fun Stuff / Decorations / Friends / Special, grilles avec
  prix, badges `Niveau`, `New`, compteur `70/75 Unlocked` ; capture
  `INVENTORY / COLLECTIONS` avec quantités, `Place`, `Starter Pack`) :
  - nouvel écran Boutique : onglets latéraux, grille d'objets, prix avec
    séparateur de milliers, badge de déblocage, détail objet (nom + description
    localisés, jamais d'identifiant technique), bouton d'achat avec étape de
    confirmation (cf. PC-11), molette/barre de défilement ;
  - Inventaire : quantités, `Placer`, objet sélectionné ; Collections :
    progression, récompenses, marqueurs d'état en icônes (plus de `[x]`) ;
  - libellés `.LANG`/tables locales, aucune valeur inventée ; conserver la
    logique d'achat existante (aucun achat implicite au clic monde) ;
  - tests de layout et de libellés (résolutions 1280×720, 938×522).
- **Priorité** : P1
- **Dépendances** : C9 intégrée (module `ui_reborn.rs`), C1 intégrée.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_shop.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  tests de `crates/reborn-app/`, `docs/progress/boutique-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets, cache utilisateur.
- **Critères de réussite** : écrans navigables souris + clavier ; tests verts ;
  suite verte.
- **Tests** : tests ciblés `reborn-app` puis `./dev agent check`.
- **Livrables** : module + écrans + tests + note
  `docs/progress/boutique-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
