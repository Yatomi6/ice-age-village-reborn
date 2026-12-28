# G1 — Élevage / familles / nurserie (`IceAgeBreeding`)

- **Identifiant** : G1 (worktree `agent/elevage`)
- **Objectif** : décoder la sérialisation `IceAgeBreeding` (`FUN_0082edbc`) et les
  règles de familles/nurserie (`FUN_00670858`, 3 emplacements, ids parents
  `+0xec`/`+0xf0`), puis fournir parseur + encodeur Rust vérifiés.
- **Priorité** : P0
- **Dépendances** : projet Ghidra (accès exclusif) ; capture de sauvegarde
  `IceAgeBreeding` si disponible (sinon documenter la limite).
- **Fichiers autorisés** : `crates/reborn-formats/src/save.rs`,
  `crates/reborn-formats/src/breeding.rs` (nouveau), `crates/reborn-formats/src/lib.rs`,
  `crates/reborn-formats/tests/`, `research/22-breeding.md`, `research/21-savestates-and-breeding.md`,
  `docs/progress/elevage.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-app/src/main.rs`,
  assets/sauvegardes/secrets.
- **Critères de réussite** : format documenté avec adresses Ghidra et provenance ;
  parseur/encodeur round-trip sur cas synthétiques ; structure des 3 slots et ids
  parents confirmée ; sémantique incertaine signalée avec niveau de confiance.
- **Tests** : `cargo test --locked -p reborn-formats` ; cas limites (taille,
  champs absents, valeurs extrêmes) ; `./dev agent check`.
- **Livrables** : module Rust + tests + `research/22-breeding.md` + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet
  remis, aucun chevauchement de chemin avec une autre branche active.
