# G2 — Façade de jeu

Branche `agent/jeu-complet`, base `028ef97f41f209900e8524bc944133ef73bc04da`.
Le module `crates/reborn-core/src/game.rs` contient la façade et ses trois tests.
`lib.rs` le déclare. `simulation.rs` expose à la crate les trois blocs E3,
la conservation de l’en-tête et le crédit plafonné. Les API de test de
`simulation.rs` et `collections.rs` partagent les données synthétiques.

## Utilisation

1. Appeler `Session::load(blocks, tables, initial, now_ms)` avec les cinq
   blocs déchiffrés, les définitions et les entrées E3 explicites. Fournir
   les seuils d’XP, le niveau et son reliquat, les soldes, le commerce,
   la grille déjà occupée et un site par objet dans l’ordre de la carte.
2. Appeler `tick(now_ms)` avant les actions. La simulation en lecture seule
   donne accès aux objets, à la grille, aux quêtes, aux soldes et à la
   nurserie. Les achats, placements depuis le stock et récoltes transmettent
   les changements de niveau aux succès. Fournir séparément les événements
   de collection avec le monde, le drapeau du modèle et le stade observés.
3. `snapshot()?.blocks()` expose IceAgeMap, IceAgeQuestStatuses,
   IceAgeBreeding, IceAgeCollections et IceAgeNewAchievements. Conserver
   le Snapshot pour `resume(tables, now_ms)` avec les mêmes définitions.
   Les notifications SNS sont recréées au chargement comme dans T1.

## Portée et limites

- Entrées canoniques uniquement. La façade refuse toute perte au réencodage
  initial, y compris les versions inconnues, entrées absentes des tables,
  renommages historiques et remplissages non reproduits. E3 peut ensuite
  activer une quête et initialiser une échéance manquante. Les fichiers,
  le chiffrement et la lecture du cache restent à la charge du client.
- Le complément en mémoire conserve soldes, XP, commerce et stock, grille,
  tâches partielles, records et partie W1 en cours. Les cinq blocs seuls
  ne permettent pas cette reprise complète. Aucun champ opaque de PlayerVO
  n’est réinterprété (research/27, confiance insuffisante pour l’XP).
- Les règles et leur confiance restent celles des modules E3, J1, Q1 et T1
  (research/22–24, 26, 31 et 33). L’occupation après adoption reste inférée.
  Aucun déclenchement d’éclosion, de croissance ou de bonus en stock ajouté.
  Les monnaies pièces et glands sont créditées une fois au plafond existant
  (FUN_008085cc, confiance élevée). Les bonus et jetons sont signalés au
  client, leur destination reste à confirmer.
- W1 (research/28) reçoit seuils, scores et barèmes externes. La session
  suit une partie à la fois, sans calcul du coût d’entrée. Le client fournit
  un temps cohérent. Les données numériques des tests sont synthétiques.

## Vérification

- `bash tools/agent.sh env cargo test --locked -p reborn-core` réussit
  avec 51 tests unitaires et 12 tests d’intégration. Les scénarios G2
  comparent partie continue et reprise hors ligne, vérifient les deux
  mini-jeux, les refus sans mutation, le rechargement et les blocs tronqués.
- `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-core/src/game.rs`
  et `git diff --check` réussissent.

- `./dev agent check` réussit (build, tests du workspace, Clippy et 24 tests Python). Des avertissements subsistent hors de game.rs.

Prochaine vérification après revue du SHA par l’intégrateur — comparer les
cinq blocs à des captures locales autorisées, en particulier le remplissage
et l’ordre des entrées. Aucun profil réel utilisé pendant G2.
