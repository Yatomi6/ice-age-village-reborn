# F1 — Mapping glyphe → codepoint Unicode

- **Identifiant** : F1 (worktree `agent/glyphes`)
- **Objectif** : déterminer l'ordre glyphe → codepoint des polices BSPRITE
  (archives 1, 3, 5, 7, 9, 11, 13) et l'exporter dans le cache.
- **Priorité** : P1
- **Dépendances** : aucune (tables et atlas locaux en lecture seule).
- **Fichiers autorisés** : `research/09-fonts.md`, `research/25-glyph-mapping.md`,
  `tools/` (nouveau script d'export), `crates/reborn-formats/src/` (module
  polices si pertinent), tests associés, `docs/progress/glyphes.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : correspondance vérifiée sur des textes réels des
  16 langues ; méthode reproductible ; cas non résolus listés.
- **Tests** : script reproductible sur cache temporaire ; `cargo test --locked -p reborn-formats`
  si code Rust ; `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : `research/25-glyph-mapping.md`, script d'export, table de
  correspondance dans le cache (hors Git), note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet,
  aucun asset propriétaire dans Git.
