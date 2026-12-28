# E4 — Tables restantes

## Résultat

- Ajout de parseurs data-driven pour `21_006`, `21_007`, `21_008`, `21_020`,
  `21_021`, `21_026`, `21_027` et `21_028` dans
  `reborn_formats::tables_extra`.
- Schémas structuraux de `21_006`, `21_020`, `21_026` et `21_028` documentés ;
  le payload des tables `21_021` et `21_027` est explicitement conservé opaque.
  `21_007` et `21_008` sont représentées comme tables vides.
- `21_026` validée en parcourant ses 576 enregistrements du cache local. Le
  lecteur de `21_028` est `FUN_007c6480` et correspond à l'index `0x1c`, pas à
  `21_027`.
- Notes complétées dans `research/08-tables.md` et
  `research/40-tables-restantes.md`.

## Fichiers

- `crates/reborn-formats/src/tables_extra.rs`
- `crates/reborn-formats/src/lib.rs`
- `research/08-tables.md`
- `research/40-tables-restantes.md`
- `docs/progress/tables-restantes.md`

## Commandes et tests

- Copie Ghidra privée : `mkdir -p /home/yatomi/tmp && cp -a /tmp/ghidra_proj /home/yatomi/tmp/ghidra_proj_e4`.
- `analyzeHeadless /home/yatomi/tmp/ghidra_proj_e4 iav -process -noanalysis -readOnly`, scripts `FindStr.java`, `DecompAt.java`, `DecompXrefs.java`, `Info.java`; base d'image confirmée `0x100000`.
- Vérification structurelle du layout `21_026` sur le cache local en lecture seule : 576 entrées consommées exactement.
- `rustfmt --edition 2021 --check crates/reborn-formats/src/tables_extra.rs` — OK.
- `bash tools/agent.sh env cargo test --locked -p reborn-formats` — OK, 56 tests unitaires et 2 tests d'intégration passés, 1 test de capture ignoré faute de `REBORN_CAPTURE_DIR`.
- `./dev agent check` — OK ; suite complète, dont Clippy et les tests
  d'infrastructure (39 tests Python).

## Limites

- Les champs numériques de `21_006`, `21_026` et `21_028` ne sont pas tous
  sémantiquement établis ; les parseurs conservent les bits sans attribuer de
  valeurs de gameplay.
- `21_020` est seulement décodée en un nom et 16 octets opaques.
- `21_021` et `21_027` n'ont pas de frontières d'enregistrement prouvées ; leur
  compteur et leur payload brut sont préservés.
- Aucune donnée issue du cache utilisateur n'est incluse dans le dépôt.
