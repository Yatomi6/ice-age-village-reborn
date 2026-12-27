# C32 — Préparation de l'implémentation du panneau P=13 Boutique

- **Identifiant** : C32 (worktree `agent/preparation-p13`) — attribuée à **agy**
  le 27 décembre 2026. Prompt : `docs/prompts/c32-preparation-p13.md`.
- **Objectif** : préparer, **sans Ghidra et sans modifier de code Rust**,
  l'implémentation 1:1 du panneau **P=13 Boutique** (suite de C21 §5 et de
  C31 en cours) :
  - inventaire de l'existant : `ui_shop.rs`, `scene_ui.rs`, `main.rs`
    (lecture seule), câblage Shop, écrans/menus actuels ;
  - présence dans le cache local en lecture seule (`~/iav-cache`) des tables
    `21_002` et ressources citées par C21 (`61cda4` : `MessagePlace`,
    `ani_sloth`, `deco_sign` ; `6e1844`/`6e17c8`), noms de clés `.LANG`
    seulement ;
  - inventaire des clés `.LANG` liées à la boutique (présence/absence, jamais
    le texte) et des sprites/textures du cache potentiellement concernés ;
  - écarts entre l'existant et la cible 1:1, dépendances vers C31, risques,
    recommandation de module et de découpage pour la tâche d'implémentation.
- **Priorité** : P1 (prépare l'implémentation après C31)
- **Dépendances** : C21/C23/C27 intégrées ; lecture seule de `~/iav-cache` ;
  aucune session Ghidra ; aucun conflit avec C28 (`ui_hud.rs`/`main.rs`) ni
  C31 (`research/71-panneau-p13.md`, Ghidra).
- **Fichiers autorisés** : `research/72-p13-preparation.md`,
  `docs/progress/preparation-p13.md`.
- **Fichiers interdits** : `crates/**`, `tools/ghidra/**`, `research/**`
  (sauf création de `72-p13-preparation.md` et lecture), `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*`, `.github/`, `tools/check.sh`,
  assets, captures, sauvegardes, secrets.
- **Critère de fin** : notes complètes et sourcées (provenance + confiance),
  aucun contenu propriétaire dans Git, `./dev agent check` vert, branche
  propre, SHA complet communiqué.
