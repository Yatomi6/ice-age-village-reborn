# D2 — Rendu de l'application : polices, glyphes et écrans 1:1

- **Identifiant** : D2 (worktree `agent/app-rendu`)
- **Objectif** : utiliser dans `reborn-app` le mapping glyphes (F1/F2), les
  atlas de polices et les repères d'écrans (I1) : rendu du texte avec les
  polices originales, positions/tailles et transitions principales. L'agent
  est autorisé à modifier `crates/reborn-app/src/main.rs`.
- **Priorité** : P1
- **Dépendances** : F1, F2, I1, Q2 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `docs/progress/app-rendu.md`, `research/30-interface-1to1.md` (notes
  d'intégration uniquement), `research/25-glyph-mapping.md` (notes).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : le client démarre, le texte est rendu via les
  atlas/mapping d'origine, tests et `./dev check` OK, vérification visuelle
  locale (captures hors Git) documentée.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : modifications app + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
