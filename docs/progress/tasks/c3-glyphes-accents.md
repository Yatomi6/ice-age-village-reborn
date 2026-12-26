# C3 — Accents et glyphes manquants (PC-17)

- **Identifiant** : C3 (worktree `agent/glyphes-accents`)
- **Objectif** : traiter les accents repliés/supprimés dans les libellés FR
  (`SUCCES`, `Debloquer`, `verrouille`, `Mode entrainement`, `Resultat`,
  `Nourriture`, apostrophe droite `L'Age`) :
  - analyser l'atlas de polices original et les frames non mappées
    (`research/25-glyph-mapping.md`, `tools/glyph_mapping.py`) ;
  - étendre le mapping glyphe → codepoint pour les glyphes accentués si les
    frames originales existent, avec provenance (blob/frame) et confiance ;
  - sinon documenter précisément l'absence (frames listées, atlas concerné,
    méthode) et mettre à jour l'outil pour un repli explicite documenté.
- **Priorité** : P2
- **Dépendances** : F1, F2, D2, V12 (fusionnés).
- **Fichiers autorisés** : `tools/glyph_mapping.py`,
  `tools/test_infra_glyph_mapping.py`, `research/25-glyph-mapping.md`,
  `docs/progress/glyphes-accents.md`. Cache local hors dépôt
  `~/iav-cache/fonts/glyph-map.json` en écriture autorisée.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, code Rust, assets versionnés,
  sauvegardes, secrets.
- **Critères de réussite** : mapping étendu ou absence documentée avec preuves,
  tests Python mis à jour et verts, note de tâche complète.
- **Tests** : `python3 -m unittest tools/test_infra_glyph_mapping.py` puis
  `./dev agent check`.
- **Livrables** : outil/test + `research/25-glyph-mapping.md` + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
