# S1 — Champs restants des sauvegardes `IceAge*`

- **Identifiant** : S1 (worktree `agent/sauvegardes`)
- **Objectif** : documenter et exposer les champs encore opaques des fichiers
  `IceAge*` (en-tête `IceAgeMap`, 18 octets d'état, `IceAgePlayerVO`, etc.) et
  confirmer la compatibilité aller-retour.
- **Priorité** : P2
- **Dépendances** : captures de sauvegardes originales disponibles (lecture seule).
- **Fichiers autorisés** : `research/11-save-format.md`, `research/27-saves-fields.md`,
  `crates/reborn-formats/src/save.rs`, tests formats, `docs/progress/sauvegardes.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : round-trip octet pour octet, champs identifiés avec
  provenance, champs inconnus explicitement listés.
- **Tests** : `cargo test --locked -p reborn-formats` ; `./dev agent check`.
- **Livrables** : documentation, code/tests, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet,
  aucune sauvegarde réelle commitée.
