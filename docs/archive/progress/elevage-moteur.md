# A1 — Nurserie dans `reborn-core`

## Résultat

- Ajout de `reborn_core::breeding::Nursery`, sans dépendance au rendu.
- Chargement/sauvegarde plaintext et chiffrée via `reborn_formats::breeding`,
avec remap des espèces historiques au chargement.
- Adoption du premier emplacement avec `state == 1` et tests synthétiques
pour l'ordre de sélection, le plein, les sauvegardes et les limites ; `kind`
est restreint aux valeurs observées `0`, `1` et `3`.
- Horloge injectée via `tick(now_ms)`. Aucune éclosion automatique n'est
simulée, car le sens de `timer_or_value` n'est pas confirmé.
- L'adoption écrit `state = 0` pour éviter de réutiliser l'emplacement. Cette
valeur est une inférence à confiance moyenne à confirmer avec une capture
occupée ; `flag` et `timer_or_value` restent opaques et à confiance moyenne.

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-formats` — réussi
  (34 unit tests, 2 tests d'intégration, 1 test de capture ignoré).
- `bash tools/agent.sh env cargo test --locked -p reborn-core` — réussi
  (16 tests).
- `./dev agent check` — réussi (17 tests d’infrastructure ; warnings Clippy
  existants dans `reborn-app`).

## Limites

Aucune capture avec bébé n'est disponible, donc la transition vers l'état
occupé et la sémantique du timer restent à confirmer dans le jeu original.
