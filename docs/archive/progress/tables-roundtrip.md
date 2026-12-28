# Transmission — E5 tables round-trip

## Résultat

Ajout de `reborn_formats::table_roundtrip` avec encodeurs typés pour les
structures déjà décodées par `tables.rs` et `tables_extra.rs`, ainsi qu'un
vérificateur `encode_table` qui rejette les tables mal formées et toute
différence octet pour octet. Les flottants sont réémis depuis leurs bits, les
valeurs opaques sont conservées, et les suffixes nuls sont acceptés uniquement
si le corps ré-encodé correspond exactement à la source.

Le cache local a validé 27 tables à l'identique. `21_003` reste non couvert en
round-trip strict car son parseur omet les cases de tâches vides. `21_010`,
`21_017` et `21_018` ne sont pas décodées par `reborn-formats`; aucun résultat
round-trip n'est revendiqué pour elles. Les détails sont dans
[`research/43-tables-roundtrip.md`](../../../research/43-tables-roundtrip.md).
Aucune table réelle n'a été copiée dans Git.

## Commandes et vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-formats` — réussi :
  60 tests unitaires, 2 tests d'intégration réussis, 1 test de capture ignoré.
  Le test de round-trip a lu le cache présent en lecture seule.
- `./dev agent check` — réussi, dont Clippy/build et 44 tests d'infrastructure.
- `rustfmt --check --edition 2024 crates/reborn-formats/src/table_roundtrip.rs`
  et `git diff --check` — réussis.
- `./dev agent conflicts --mine` — aucun chevauchement partagé.

Les vérifications affichent des avertissements préexistants de Clippy dans
`reborn-app` et des exemples de `reborn-formats`; aucune modification n'y a été
faite.

## Limites et prochaine action

L'encodeur refuse les chaînes ou vecteurs impossibles à représenter, mais ne
prétend pas confirmer la sémantique de gameplay des champs bruts. La
reconstruction de `21_003` nécessiterait que son modèle conserve la position
des cases de tâches vides. Vérifier le SHA transmis et intégrer depuis le
coordinateur; ne pas fusionner cette branche ici.
