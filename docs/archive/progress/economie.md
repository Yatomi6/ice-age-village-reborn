# Progression E1 — Économie et progression

Branche : `agent/economie`. Base : `c68ef2d`. Date : 26 décembre 2026.

## Résultat

- `research/24-economy.md` : rapport complet (tables `21_002` corrigée,
  `21_000`, `21_015`, `21_029`, `21_001` rendements/durées, `21_019` devises,
  `21_011` niveaux, `21_023`/`21_025` VIP, `21_016` projets, portefeuille,
  formules de nourrissage, ramassage, XP, personnalisation d'habitat, bonus
  VIP générique, rush partiel), avec provenance Ghidra + table et niveau de
  confiance pour chaque valeur.
- `research/08-tables.md` : ajout des schémas `21_002`, `21_000`, `21_029`,
  `21_015`, note `21_006` et correction « ancien parseur `prices.rs` décalé ».
- `crates/reborn-formats/src/tables.rs` : ajout data-driven avec tests
  synthétiques :
  - `parse_shop_entries` / `ShopEntry::effective_price()` (`21_002`, schéma
    exact de `FUN_006681ac` ; rejette la variante étendue `tag == 1_000_000`
    absente de la table livrée) ;
  - `parse_indexed_floats` (`21_000`, `FUN_0067cf20`) ;
  - `parse_level_progress` (`21_029`, `FUN_0082e520`) ;
  - `parse_frenzy_config` (`21_015`, `FUN_00727168`/`FUN_008734e8`/`FUN_00727c9c`) ;
  - `vip_adjust_percent` (formule générique des modificateurs VIP, troncature
    flottante du cast C).

## Commandes exécutées

```bash
bash tools/agent.sh env cargo test --locked -p reborn-formats
./dev agent check
```

Vérifications de schéma sur les tables réelles (hors dépôt, lecture seule)
par scripts Python et Ghidra `analyzeHeadless -readOnly` (projet
`/tmp/ghidra_proj`, `iav`) ; sorties non conservées dans le dépôt.

## Tests

- `cargo test --locked -p reborn-formats` : OK (tous les tests, dont
  `tables::economy_tests::*`, après correction du test `parses_indexed_floats`).
- `./dev agent check` : OK (10 tests Python OK, build/clippy OK avec avertissements préexistants dans `reborn-app` et `reborn-formats`).

## Limites

- Zone `0x4c4250–0x4c5200` (chargeurs de tables) et `0x585xxx–0x587xxx`
  (rush) sans fonctions définies dans le projet Ghidra lecture seule :
  formules d'accélération partielles.
- Encodage du portefeuille (`FUN_00808484`/`FUN_0080951c`) documenté mais pas
  réimplémenté.
- Champs `tag` (`21_002 +0x30`), `field_44`, `field_48`, `field_4c`,
  `ints[3]`/`[6]`/`[7]` (`21_001`), et sémantique de `21_000`, `21_015`,
  `21_029` : confiance basse, appelant en jeu non confirmé.
- Inventaire `IceAgeInventory` et bonus quotidien `IceAgeDailyBonus` : seules
  les références chaînes sont localisées ; contenu non décodé.
- `prices.rs` non modifié (hors périmètre autorisé) ; le corriger dans une
  tâche ultérieure qui autorise ce fichier.
- Aucun test en jeu : provenance = décompilation + tables réelles + tests
  synthétiques.

## Prochaine action

Réimplémenter l'encodage portefeuille (`FUN_00808484`/`FUN_0080951c`) et
décompiler la logique de rush dans une copie du projet Ghidra où les
fonctions de `0x585xxx` peuvent être créées ; puis corriger `prices.rs`.
