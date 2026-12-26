# F2 — Suite du mapping glyphes

- **Identifiant** : F2 (worktree `agent/glyphes-suite`)
- **Objectif** : terminer F1 : résoudre les frames non mappées
  (`unresolved_frames` de `~/iav-cache/fonts/glyph-map.json` pour les atlas
  5/7/9/11, accents latins étendus et symboles de `1_000`, kana de `11_000`)
  et corriger `crates/reborn-formats/src/bsprite.rs` pour l'index de module
  tronqué à 10 bits des atlas >1024 modules (module = frame - 1).
- **Priorité** : P1
- **Dépendances** : F1 (mergé).
- **Fichiers autorisés** : `tools/glyph_mapping.py`,
  `tools/glyph_corrections.json`, `tools/test_infra_glyph_mapping.py`,
  `crates/reborn-formats/src/bsprite.rs`, tests `reborn-formats`,
  `research/25-glyph-mapping.md`, `research/09-fonts.md`,
  `docs/progress/glyphes-suite.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : taux de couverture maximisé et documenté, frames
  restantes listées, `bsprite.rs` gère >1024 modules avec test, round-trip
  visuel vérifié sur quelques glyphes.
- **Tests** : tests Python `test_infra_glyph_mapping.py`,
  `cargo test --locked -p reborn-formats`, `./dev agent check`.
- **Livrables** : mapping complété, correctif `bsprite.rs` + tests, docs, note.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
