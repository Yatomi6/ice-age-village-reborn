# B2 — Boutique, inventaire, décorations et bâtiments fun

- **Identifiant** : B2 (worktree `agent/boutique-inventaire`)
- **Objectif** : décompiler et documenter les règles d'achat/vente, inventaire,
  décorations, bâtiments fun et conditions de disponibilité, puis exposer les
  parseurs nécessaires (data-driven).
- **Priorité** : P1
- **Dépendances** : copie privée du projet Ghidra (lecture seule) ;
  `~/iav-cache` en lecture seule ; E1.
- **Fichiers autorisés** : `research/08-tables.md` (compléments),
  `research/33-boutique-inventaire.md`, `crates/reborn-formats/src/shop.rs`
  (nouveau), `crates/reborn-formats/src/lib.rs`, tests `reborn-formats`,
  `docs/progress/boutique-inventaire.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : champs et formules sourcés, provenance + confiance,
  parseurs sans valeurs codées en dur, limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-formats` ;
  `./dev agent check`.
- **Livrables** : doc, parseurs/tests, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
