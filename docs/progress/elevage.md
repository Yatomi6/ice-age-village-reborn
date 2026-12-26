# G1 — Élevage / familles / nurserie (`IceAgeBreeding`)

## Résultat

- Décompilé `FUN_0082edbc` (désérialiseur) en lecture seule avec Ghidra
  headless sur `/tmp/ghidra_proj` (`DecompAt.java 0x0082edbc`).
- Confirmé le format de `IceAgeBreeding` : 3 emplacements consécutifs, chacun
  `u16 len + species`, `i64 baby_id`, `i64 parent_a`, `i64 parent_b`, `u8 flag`,
  `u32 +0x90`, `i32 +0x9c`, `u32 +0xc0` (37 octets fixes + chaîne = 117 o,
  bourrage à 120 o pour les blocs XTEA de 8 o).
- Remap des anciens ids d'espèce relevé depuis le désérialiseur
  (`ani_up1wombat` → `ani_up8wombat`, etc.).
- Ajouté `crates/reborn-formats/src/breeding.rs` (`NurserySlot`,
  `BreedingFile::parse`/`encode`, `decode`/`encode_encrypted`,
  `normalize_species_name`) et exporté le module dans `lib.rs`.
- Documentation : `research/22-breeding.md`, mise à jour de
  `research/21-savestates-and-breeding.md`.

## Tests exécutés

- `bash tools/agent.sh env cargo test --locked -p reborn-formats breeding` :
  5 tests synthétiques OK (capture vide, valeurs extrêmes, aller-retour
  chiffré + bourrage, remap des noms, rejets).
- Vérification ponctuelle sur la capture réelle
  `/tmp/cap1/.../IceAgeBreeding` : déchiffrement, parsing et ré-encodage
  identiques octet pour octet (test temporaire supprimé ensuite).
- `bash tools/agent.sh env ./dev agent check` : OK (voir remise).

## Provenance et confiance

- Ordre et tailles des champs : élevée (sérialiseur `FUN_0082ecdc`,
  désérialiseur `FUN_0082edbc`, captures `/tmp/cap1` et `/tmp/cap2`
  identiques).
- Ids parents : élevée (`FUN_00670858`, entité `+0xec`/`+0xf0`).
- `state` `+0xc0` : élevée (`== 1` requis pour occuper un emplacement).
- `flag` `+0xd8`, `timer_or_value` `+0x90`, `kind` `+0x9c` : moyenne
  (valeurs par défaut de la capture et paramètres d'adoption connus, sens
  métier restant à confirmer).

## Limites

- Aucune capture avec un bébé réel (emplacement occupé) : `flag`,
  `timer_or_value`, `kind` et l'unicité de `baby_id` restent à valider en jeu.
- Le comportement du jeu quand l'espèce est absente de la table d'entités
  (champs ignorés) est documenté mais le parseur conserve les octets lus pour
  l'aller-retour 1:1.
