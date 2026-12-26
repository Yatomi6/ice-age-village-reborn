# B2 — Boutique, inventaire, décorations et bâtiments fun

- **Branche** : `agent/boutique-inventaire`
- **Périmètre** : `research/33-boutique-inventaire.md`, `research/08-tables.md`,
  `crates/reborn-formats/src/shop.rs`, `crates/reborn-formats/src/lib.rs`,
  `docs/progress/boutique-inventaire.md`.

## Résultats

- Décompilation en lecture seule via copie privée du projet Ghidra
  (`/home/yatomi/tmp/ghidra_proj_b2`, base `0x100000`) et recoupement sur
  `~/iav-cache/tables/{21_000,21_001,21_002}.bin`.
- **Boutique / prix** (`FUN_006681ac`, `FUN_006ae35c`, `FUN_00668864`,
  `FUN_004b8598`) :
  - Format court (`21_002.bin`) et format étendu (`IceAgeMarketPrices`,
    `start_ts`/`end_ts` et drapeaux `+0x68`/`+0x69`/`+0x6b`) décodés.
  - Prix effectif avec solde globale (`shop_mgr + 0x108`, `DAT_01658630 = 100.0f`).
  - Mapping des devises (`flags` : `0`=pièces, `1`=glands, `2`=slot `5` via
    `field_5c`, `3`=slot `3`, `5`=slot `5`).
  - Remise de membre de famille d'animal (`FUN_0049ab18` : clés `21_000`
    `798`/`799`/`800`, `DAT_01658650 = 0.01f`, puis VIP `FUN_0049ac34`).
- **Vente** (`FUN_006f1a90`) : remboursement en pièces = `21_001` `ints[3]`
  (`+0xf4`) — 5 % pour 113/153 objets en pièces, 50 fixe pour les animaux,
  5 fixe pour les décos/fun en glands.
- **Décorations** (`FUN_00499c54`, `FUN_0049a1fc`, `FUN_008696e4`,
  `FUN_008696fc`) : aura `ints[7]` (`+0x104`), marge `+3` tuiles par côté,
  chevauchement AABB strict, boost VIP `DecoBonus_Increase`, arrondi `iround`.
- **Bâtiments fun** (`21_001`, 95 entrées `type=1, subtype=0`) : mêmes champs
  économiques (`ints[0]`, `ints[3]`, `ints[4]`, `ints[5]`) + bonus déco.
- **Inventaire** (`IceAgeInventory` : `FUN_0069d8e8`, `FUN_0069d9d0`,
  `FUN_0069dd68`, `FUN_0069e680`, `FUN_0069edb4`, `FUN_00787c7c`,
  `FUN_00832e9c`) : types `<= 3` uniquement, retrait de `4` unités pour les
  animaux, parseur binaire versionné (1 et 2+).
- Nouveau module `crates/reborn-formats/src/shop.rs` (réexporté dans `lib.rs`)
  avec tests unitaires synthétiques.

## Limites

- La vérification UI exacte de `ShopEntry::category` (`+0x64`) en tant que
  niveau de déblocage n'a pas été décompilée (confiance moyenne).
- Aucune formule n'a été testée en jeu ; seuls Ghidra et les tables réelles
  constituent la provenance.
- Correction de documentation notée pour `21_001` (`ints[0..7]` sont à
  `+0xe8..+0x104`, `+0x13a` est lu avant `+0x13c`).

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-formats` : OK (exit 0)
- `./dev agent check` : OK (exit 0, 24 tests Python OK)
