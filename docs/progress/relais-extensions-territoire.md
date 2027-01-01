# Relais `extensions-territoire` — acheter une extension adjacente

Problème **B** des problèmes du 1er janvier 2027. Note complète :
[research/269-extensions-territoire.md](../../research/269-extensions-territoire.md).

## Ce qui est livré

- **Geste** : clic sur une parcelle verrouillée adjacente (bord à bord) au
  territoire, en jeu libre → confirmation P3 avec
  `MainLand_Expansion_Confirmation` (`%d \[29]`), `Oui` débite les glands et
  ouvre la parcelle, `Plus tard` ferme. Solde insuffisant : message
  `MessageIAP_Popup_ConnectionFailedCash` (`%s`).
- **Adjacence** : quatre voisines `(x ± 7, y)` et `(x, y ± 14)`
  (`0050f44c`), aucune diagonale ; parcelle dans la grille 98 × 98.
- **Prix** (`0051713c`, table `21_000`) : première extension offerte (clé 0),
  puis 10, 20, …, 99 glands, 105 puis +5 jusqu'à 170, plafond 170.
- **État** : grille (`0x400` libéré sur 7 × 14), sol redessiné ; carte locale
  `IceAgeMap` (`land_lock` premier mot i16 à 1) relue au chargement avec
  `REBORN_SAVE_ON=1`.
- **Tests** : `reborn-core::land` (5 tests : adjacence, limites, clés de
  prix, croissance/plafond, débit/refus) ; `profile::` (écriture et relecture
  `land_lock`) ; capture ignorée `land_expansion_capture` (confirmation,
  parcelle achetée, prix 10 au deuxième achat).

## Ce qui reste ouvert

Voir U086 : rappel exact de P14 vers `00517a30` (branche pièces non câblée),
remise VIP `LandExpansionPrice_Discount`, débit en mémoire hors carte locale.

## Commandes

```bash
cargo test --locked -p reborn-core land::
cargo test --locked -p reborn-app profile::
REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp/land-fr \
  cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture
./dev check
```

## Lancement propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
