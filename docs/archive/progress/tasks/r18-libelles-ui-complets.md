# R18 — Inventaire des libellés UI complété (suite R17)

- **Identifiant** : R18 (worktree `agent/libelles-ui-complets`)
- **Objectif** : à partir de l'audit R17
  (`docs/design/ui-reborn-audit-langues.md`), compléter la spécification
  `docs/design/ui-reborn-libelles.md` (R13) :
  - ajouter les 16 clés utilisées par le code et absentes de l'inventaire
    (§5 de l'audit), avec leur écran et leur provenance (code client +
    cache local EN/FR) ;
  - signaler les 264 clés de l'inventaire encore non utilisées (écrans à
    venir) sans les supprimer ;
  - mettre à jour le rattachement écran quand le code montre un autre écran
    (ex. `MainHelp_Resources_*`) ;
  - si l'outil `tools/ui_reborn_labels.py` produit l'inventaire, synchroniser
    son test `tools/test_infra*.py` sans casser la CI ;
  - relancer `python3 tools/audit_ui_lang.py --lang-dir ~/iav-cache/lang --md /tmp/r18-audit.md`
    (lecture seule, sorties hors dépôt) et consigner le comptage avant/après
    dans la note.
- **Priorité** : P2
- **Dépendances** : R17 intégrée (`28fa15c`), R13 intégrée, cache local
  hors dépôt (lecture seule).
- **Fichiers autorisés** : `docs/design/ui-reborn-libelles.md`,
  `docs/progress/libelles-ui-complets.md`, `tools/ui_reborn_labels.py`,
  `tools/test_infra_labels*.py` si l'outil est touché.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, tout code Rust, assets, sauvegardes, secrets,
  accès jeu (adb/Waydroid).
- **Critères de réussite** : inventaire couvrant les 55 clés utilisées par le
  code ; aucune valeur `.LANG` recopiée dans le dépôt ; tests Python verts ;
  suite verte.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` puis
  `./dev agent check`.
- **Livrables** : inventaire mis à jour + note
  `docs/progress/libelles-ui-complets.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
