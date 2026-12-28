# J1 — Simulation déterministe

Branche `agent/simulation-core`, base `f756aa18d74ee80420f26b12fc2faa5fa1610193`.

## Intégration

- `crates/reborn-core/src/simulation.rs` orchestre les modules existants en mémoire. `Simulation::start` reçoit le catalogue, le jeu configuré, les quêtes, la grille initialisée, la nurserie et l'heure en millisecondes. `tick` synchronise jeu et nurserie. Aucun accès au profil, au réseau ou au rendu.
- `src/lib.rs` exporte la simulation et la grille. `src/quests.rs` expose la sélection active à la crate. Les deux fichiers partagent leurs données synthétiques entre tests. `src/village.rs` rend la grille clonable. `tests/village.rs` utilise désormais le module public. Aucune modification du client ou de l'élevage.
- `checkpoint` encode en mémoire la carte, les statuts et la nurserie en clair. Il rejette une conversion de carte ou de statuts avec perte. Fournir la carte de base au premier point de reprise pour préserver son en-tête. `Checkpoint::resume` redécode ces blocs avec les mêmes définitions et une heure explicite.
- La grille, les soldes, le niveau, les XP, les seuils et les tâches partielles accompagnent les blocs en mémoire. La reprise complète après arrêt du processus reste hors de portée de ces trois formats seuls. Aucun champ opaque détourné.

## Provenance et limites

- E1, `research/24-economy.md`, `Game` et `Catalog` — seuils de `21_011` fournis via `Game::set_level_steps` (confiance élevée). Cycle et gain issus de `21_001`, indices 1 et 4 selon le moteur actuel (confiance moyenne). Fournir des prix en pièces déjà résolus, en tenant compte du décalage documenté de `prices.rs` et de `ShopEntry::effective_price`. Aucun calcul VIP ou LiveOps.
- Q1, `research/23-quest-rewards.md` — suivi limité aux types 2, 9 et 19 de `QuestLog`. Récompenses de base appliquées une fois à la clôture selon les trois accesseurs de `QuestDef` (confiance élevée). Le champ secondaire `Game.acorns` sert de solde d'indice 1. Son libellé et celui du drapeau d'activation restent de confiance moyenne.
- V1, `research/26-village-rules.md` — contrôle strict et occupation par bits (confiance élevée). L'appelant fournit séparément coordonnées de carte, empreinte, masques et occupation de départ. La conversion reste inconnue.
- A1, `research/22-breeding.md` — premier emplacement d'état 1 (confiance élevée). État 0 après adoption, sens du drapeau et du compteur de confiance moyenne. Aucune éclosion déduite du temps.

## Vérification

Les chiffres de test sont synthétiques. Le parcours compare les blocs et compteurs après exécution continue et après reprise en pleine quête. Il couvre le passage de niveau, l'occupation, l'adoption, les échéances et l'absence de double récompense après rechargement. Deux autres tests couvrent les refus, l'en-tête et les coordonnées hors intervalle.

- `bash tools/agent.sh env cargo test --locked -p reborn-core simulation::` — 3 réussites.
- `bash tools/agent.sh env cargo test --locked -p reborn-core` — 19 tests unitaires et 8 tests de grille réussis.
- `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-core/src/simulation.rs crates/reborn-core/tests/village.rs` — réussi.
- `./dev agent check` — build, tests et Clippy réussis, 24 tests Python réussis. Un test Rust ignoré dans le workspace et avertissements Cargo et Clippy, aucun dans `simulation.rs`.

Prochaine vérification après intégration du lot familles-élevage sur main — rejouer le scénario avec les transitions d'emplacement validées par une capture de nurserie occupée.
