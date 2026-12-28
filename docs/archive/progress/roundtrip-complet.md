# E6 — Round-trip complet des tables restantes

- **Branche** : `agent/roundtrip-complet`
- **Périmètre** : parsers/encodeurs `21_003`, `21_010`, `21_017`, `21_018` dans
  `reborn-formats`, tests synthétiques, rapport de format.
- **Résultat** : `encode_table` couvre désormais les quatre tables. Les cases
  de tâches vides de `21_003` sont conservées dans `QuestRecord` ; la vue
  gameplay `QuestDef.tasks` continue de les omettre. Les tables `21_010`,
  `21_017` et `21_018` gardent l'ordre des entrées, les champs opaques et les
  listes variables nécessaires au ré-encodage. Les parseurs rejettent les
  longueurs tronquées et UTF-8 invalide, bornent les allocations et conservent
  un suffixe nul de 0 à 8 octets lorsqu'il est présent.
- **Schéma/provenance** : `research/49-roundtrip-complet.md`, basé sur
  `tools/wordlist_extract.py`, `research/06-xor32.md`,
  `research/23-quest-rewards.md`, `research/28-mini-jeux-dino.md` §5.1 et le
  décodeur de `21_017` documenté dans `reborn-core`.
- **Commandes et tests réussis** :
  - `bash tools/agent.sh env cargo test --locked -p reborn-formats` — 63 tests
    unitaires, 2 tests d'intégration, 6 tests de robustesse réussis ; 1 test de
    capture ignoré (données de capture externes requises). Le test local de
    round-trip lit le cache sans écrire ni afficher les données.
  - `rustfmt --check --edition 2021 crates/reborn-formats/src/quests.rs crates/reborn-formats/src/tables.rs crates/reborn-formats/src/tables_extra.rs crates/reborn-formats/src/table_roundtrip.rs`
  - `./dev agent check` — réussite ; les avertissements Clippy existants dans
    `reborn-app` restent hors périmètre.
  - `git diff --check`.
- **Limites** : l'en-tête de `21_010` reste opaque ; les champs numériques de
  `21_017`/`21_018` sont conservés sans nouvelle interprétation gameplay.
  `encode_quests(&[QuestDef])` ne peut pas inventer les trous d'origine, puisque
  l'API historique filtre les tâches vides ; le chemin strict utilise
  `parse_quest_records` / `encode_quest_records` et `encode_table(3)` sans
  modifier les consommateurs. Les caches observés ne démontrent pas la
  compatibilité avec toutes les variantes de tables.
- **Vérification de format globale** : le `cargo fmt --all -- --check` initial
  signale des diffs préexistants dans `crates/reborn-app/src/main.rs` et les
  exemples de `reborn-formats`, hors des chemins modifiables de cette tâche ;
  les quatre modules modifiés passent `rustfmt --check`.
- **Prochaine vérification** : revue de la branche puis `./dev agent finish`.
