# R17 — Audit des chaînes d'interface et de la couverture `.LANG` du client

- **Identifiant** : R17 (worktree `agent/audit-libelles-client`)
- **Objectif** : outiller et documenter l'état des textes affichés par le
  client Reborn (UI Reborn C9 et suivantes), sans modifier le client :
  - outil Python `tools/audit_ui_lang.py` (stdlib seulement) : scanner
    `crates/reborn-app/src/*.rs`, extraire les littéraux de chaînes des
    appels d'interface (libellés, titres, boutons, messages), séparer les
    clés `.LANG` (texte localisé via `ui.lang` / `label(...)`) des chaînes
    codées en dur ; sortie Markdown et JSON, regroupée par fichier et par
    écran ; option `--lang-dir <dir>` pour croiser avec le cache local
    (`~/iav-cache/lang/`, jamais requis) et signaler les clés sans texte FR
    ou EN ; `--root <dir>` pour les tests synthétiques ;
  - rapport `docs/design/ui-reborn-audit-langues.md` : comptage, chaînes en
    dur restantes (classées : à déplacer vers `.LANG`, voulues/techniques :
    `?`, jetons, identifiants), clés `.LANG` introuvables, écarts avec
    `docs/design/ui-reborn-libelles.md` (R13) et `tools/ui_reborn_labels.py`,
    recommandations pour C11, C12, C13, C14, C15, C16, C5, C6, C7 ; aucune
    valeur de gameplay inventée, aucune chaîne présentée comme réelle sans
    provenance ;
  - tests synthétiques `tools/test_infra_audit_ui.py` (sans cache réel,
    exécutables en CI) ;
  - consigner résultat, commandes, tests et limites dans
    `docs/progress/audit-libelles-client.md`.
- **Priorité** : P2 (utile, non bloquant).
- **Dépendances** : aucune. Ne dépend pas de l'accès au jeu original (pas de
  Waydroid, pas d'`adb`, pas de Ghidra).
- **Contexte** : C9 (`crates/reborn-app/src/ui_reborn.rs` + HUD) est intégrée ;
  C10 (`agent/boutique-reborn`, `ui_shop.rs`) est en cours d'intégration et
  ne sera visible que sur `main` après celle-ci. L'outil doit lire les
  fichiers présents, pas d'hypothèse sur une liste fixe d'écrans.
- **Fichiers autorisés** : `tools/audit_ui_lang.py`,
  `tools/test_infra_audit_ui.py`, `docs/design/ui-reborn-audit-langues.md`,
  `docs/progress/audit-libelles-client.md`.
- **Fichiers interdits** : code Rust, `crates/`, `Cargo.*`, `AGENTS.md`,
  `PROGRESS.md`, `docs/progress/board.md`, `.github/`, `tools/check.sh`,
  assets, sauvegardes, secrets, captures.
- **Tests** : `bash tools/agent.sh env python3 -m unittest
  tools/test_infra_audit_ui.py` puis `bash tools/agent.sh env ./dev agent check`.
- **Critère de fin** : outil + rapport + tests OK ; `./dev agent check` vert ;
  note `docs/progress/audit-libelles-client.md` ; `./dev agent finish` et SHA
  complet.
