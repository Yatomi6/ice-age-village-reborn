# A1 — Élevage dans le moteur (`reborn-core`)

- **Identifiant** : A1 (worktree `agent/elevage-moteur`)
- **Objectif** : intégrer le format `IceAgeBreeding` décodé (G1,
  `research/22-breeding.md`) dans `reborn-core` : état de la nurserie
  (3 emplacements), adoption d'un bébé, sérialisation/désérialisation via
  `reborn_formats::breeding`, règles déterministes (temps injecté).
- **Priorité** : P1
- **Dépendances** : G1 (format `IceAgeBreeding` déjà mergé).
- **Fichiers autorisés** : `crates/reborn-core/src/breeding.rs` (nouveau),
  `crates/reborn-core/src/lib.rs` (déclaration du module uniquement), tests
  `reborn-core`, `research/22-breeding.md` (précisions),
  `docs/progress/elevage-moteur.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : API testable sans rendu, temps injecté,
  comportement sourcé par `research/22-breeding.md` et `FUN_00670858`,
  limites documentées (champs `flag`/`timer_or_value` à confiance moyenne).
- **Tests** : `cargo test --locked -p reborn-core` ; cas synthétiques ;
  `./dev agent check`.
- **Livrables** : module + tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
