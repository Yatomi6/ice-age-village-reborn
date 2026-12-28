# Q4 — Suivi étendu des types de tâches de quête dans le moteur

- **Identifiant** : Q4 (worktree `agent/suivi-taches-quetes`) — attribuée à
  FreeBuff le 27 décembre 2026.
- **Objectif** : étendre le suivi automatique des tâches dans
  `crates/reborn-core/src/quests.rs` au-delà des kinds 2, 9 et 19, uniquement
  pour les kinds et sémantiques déjà documentés par la recherche
  (`research/12-quests.md`, `research/23-quest-rewards.md` : 52 `TaskKind`,
  modèles de progression `FUN_006c6428` — correspondance d'entité, valeur
  absolue, liste d'entités, incrément — et déclencheurs périodiques
  `FUN_006caac0`).
  - Ajouter les API déterministes nécessaires (temps injecté, aucun accès
    affichage) et les brancher dans `Simulation` quand l'événement existe
    déjà (placement, récolte, pièces, autres événements sourcés).
  - Ne pas modifier la sémantique actuelle des kinds 2/9/19 ni le format de
    sauvegarde ; conserver reprise/`Checkpoint` identiques.
  - Documenter chaque kind traité (provenance, confiance, déclencheur) et
    lister explicitement ceux qui restent non suivis et pourquoi dans
    `research/61-suivi-taches-quetes.md`.
- **Priorité** : P1
- **Dépendances** : Q1 intégrée, recherche 12/23 disponible. **Aucun accès
  Ghidra** (Copilot C15 le réserve) ; aucun fichier `reborn-app`,
  `reborn-formats` ou UI.
- **Fichiers autorisés** : `crates/reborn-core/src/quests.rs`,
  `crates/reborn-core/src/simulation.rs`, `crates/reborn-core/src/game.rs`
  (+ tests dans ces fichiers), `research/61-suivi-taches-quetes.md`,
  `docs/progress/suivi-taches-quetes.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, `crates/reborn-app/**`, `crates/reborn-formats/**`,
  assets, sauvegardes, secrets.
- **Critère de fin** : kinds sourcés suivis et testés, aucun kind inventé,
  tests verts, `./dev agent finish` et SHA complet.
