# E1 — Économie / progression

- **Identifiant** : E1 (worktree `agent/economie`)
- **Objectif** : décompiler et documenter prix, production, durées, déblocages,
  récompenses de niveau, bonus VIP (`21_023`/`21_025`), accélérations,
  inventaire, nourrissage et améliorations d'habitats.
- **Priorité** : P1
- **Dépendances** : G1 et Q1 (libération du projet Ghidra) ; tables `~/iav-cache/tables/`.
- **Fichiers autorisés** : `crates/reborn-formats/src/tables.rs`,
  `research/08-tables.md`, `research/24-economy.md`, tests formats,
  `docs/progress/economie.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : formules et champs sourcés (adresse Ghidra + table),
  confiance indiquée, parseurs data-driven sans valeur codée en dur.
- **Tests** : `cargo test --locked -p reborn-formats` ; jeux synthétiques ;
  `./dev agent check`.
- **Livrables** : `research/24-economy.md`, parsers/tests éventuels, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet,
  pas de chevauchement avec G1/Q1/V1.
