# Prompt FreeBuff — Q4 « Suivi étendu des types de tâches de quête »

Tu es l'agent **FreeBuff** de la tâche Q4 (worktree `agent/suivi-taches-quetes`,
branche `agent/suivi-taches-quetes`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/q4-suivi-taches-quetes.md`, `docs/progress/board.md`,
`research/12-quests.md`, `research/23-quest-rewards.md`,
`crates/reborn-core/src/quests.rs`, `crates/reborn-core/src/simulation.rs`,
`crates/reborn-core/src/game.rs`, et en lecture seule
`crates/reborn-formats/src/quests.rs` (définitions `TaskDef`/`TaskKind`).
Vérifie `git status -sb` et `./dev agent conflicts --mine`.

## Objectif

Le moteur ne suit aujourd'hui que 3 kinds sur 52 (2 = placer/obtenir,
9 = récolter, 19 = collecter des pièces). Étends le suivi dans
`crates/reborn-core/src/quests.rs` **uniquement pour les kinds et sémantiques
déjà sourcés** par `research/12-quests.md` et `research/23-quest-rewards.md` :

- modèles de progression documentés (`FUN_006c6428` : correspondance d'entité,
  valeur absolue, liste d'entités, incrément) et déclencheurs périodiques
  (`FUN_006caac0`) ;
- expose des méthodes déterministes (compteur explicite, temps injecté,
  aucun accès rendu/fichier) pour les événements disponibles dans
  `Simulation` : placement/achat, récolte, pièces, autres événements déjà
  tracés par le code ;
- branche ces méthodes dans `Simulation` là où l'événement existe ;
- ne change pas la sémantique actuelle des kinds 2/9/19, ne change pas le
  format de sauvegarde, et vérifie que `Checkpoint`/reprise restent identiques ;
- aucun accès Ghidra (Copilot C15 l'utilise en exclusivité) : travaille
  seulement depuis la recherche existante. Si une sémantique ou un champ
  manque, ne l'invente pas : laisse le kind non suivi et note-le ;
- documente dans `research/61-suivi-taches-quetes.md` un tableau : kind,
  sémantique, déclencheur, provenance (section de recherche), confiance,
  implémenté oui/non + raison ; ajoute des tests synthétiques dans
  `quests.rs` (progression, liste d'entités, incrément, complétion unique,
  kinds non suivis inertes, reprise).

## Concurrence à respecter

- **Codex C17** modifie `crates/reborn-app/**` : ne touche pas l'application.
- **Copilot C15** modifie `ui_tutorial.rs`, `main.rs` et
  `crates/reborn-formats/**` : ne touche pas ces fichiers.
- **FreePi R20** écrit outils/docs hors code Rust : ne le modifie pas.

## Périmètre fichiers

Autorisés : `crates/reborn-core/src/quests.rs`,
`crates/reborn-core/src/simulation.rs`, `crates/reborn-core/src/game.rs`
(+ tests dans ces fichiers), `research/61-suivi-taches-quetes.md`,
`docs/progress/suivi-taches-quetes.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, `crates/reborn-app/**`, `crates/reborn-formats/**`,
assets, sauvegardes, secrets.

## Tests et remise

- `bash tools/agent.sh env cargo test -p reborn-core --locked`
- `bash tools/agent.sh env ./dev agent check`
- Commits courts par responsabilité. Consigne résultat, commandes, tests et
  limites dans `docs/progress/suivi-taches-quetes.md`.
- Termine par `./dev agent finish` et rends le SHA complet, les chemins
  touchés, les tests exécutés et les limites.
