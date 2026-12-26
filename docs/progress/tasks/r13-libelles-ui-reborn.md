# R13 — Inventaire des libellés `.LANG` de l'UI Reborn

- **Identifiant** : R13 (worktree `agent/libelles-ui-reborn`)
- **Objectif** : outiller et documenter les libellés localisés (français et
  anglais) nécessaires aux écrans UI Reborn, sans modifier le client :
  - outil Python `tools/ui_reborn_labels.py` : construire un inventaire des
    clés `.LANG` par écran (HUD village, boutique, inventaire, collections,
    nurserie, carte/social, mini-jeux, pause/options, VIP/IAP, statut/
    dialogue) avec le texte FR et EN issu du cache local
    (`~/iav-cache/lang/`), les clés manquantes et les textes vides ;
  - rapport `docs/design/ui-reborn-libelles.md` : tableaux par écran, clés
    proposées et clés réellement présentes dans les `.LANG`, confusion
    signalée, aucune valeur de gameplay inventée ;
  - tests synthétiques `tools/test_infra_ui_labels.py` (sans cache réel),
    exécutables en CI.
- **Priorité** : P2 (utile, non bloquant : les tâches C9..C13 lisent les
  `.LANG` directement).
- **Dépendances** : aucune (C1/C3 intégrées pour le contexte `.LANG`).
- **Fichiers autorisés** : `tools/ui_reborn_labels.py` (nouveau),
  `tools/test_infra_ui_labels.py` (nouveau), `docs/design/ui-reborn-libelles.md`
  (nouveau), `docs/progress/libelles-ui-reborn.md` (nouveau).
- **Fichiers interdits** : code Rust, `crates/`, `Cargo.*`, `AGENTS.md`,
  `PROGRESS.md`, `docs/progress/board.md`, `.github/`, `tools/check.sh`,
  assets, sauvegardes, secrets.
- **Critère de fin** : outil + rapport + tests OK ; `bash tools/agent.sh env
  ./dev agent check` vert ; note `docs/progress/libelles-ui-reborn.md` avec
  files/tests/limites ; `./dev agent finish` et SHA complet.
