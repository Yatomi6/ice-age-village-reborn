# Relais `extensions-territoire` — acheter une extension adjacente

Problème **B** des problèmes du 1er janvier 2027. Note complète :
[research/269-extensions-territoire.md](../../research/269-extensions-territoire.md).

## Ce qui est livré

- **Geste** : clic sur une parcelle verrouillée adjacente (bord à bord) au
  territoire, en jeu libre → panneau d'achat P14 (`19_020`) : personnage,
  panneau, titre, message, deux cartes « Glands » et « Pièces » avec
  illustration, barre verte et prix (icône inline). Un clic sur une carte
  ouvre la confirmation P3 `MessageLandExpansionConfirm` ;
  `Oui` débite la monnaie, lance l'animation `58_004` (Scrat qui fissure la
  glace) sur la parcelle puis la libère à la fin ; `Plus tard` ferme.
  Solde insuffisant : message `MessageIAP_Popup_ConnectionFailedCash` (`%s`).
- **Adjacence** : quatre voisines `(x ± 7, y)` et `(x, y ± 14)`
  (`0050f44c`), aucune diagonale ; parcelle dans la grille 98 × 98.
- **Prix** (`0051713c`, table `21_000`) : première extension offerte (clé 0),
  puis 10, 20, …, 99 glands, 105 puis +5 jusqu'à 170, plafond 170.
- **État** : grille (`0x400` libéré sur 7 × 14), sol redessiné par
  `plot_layers` sur la grille **14 × 7 parcelles** de `0052ba68` (pas de
  colonne 7 cases X, pas de ligne 14 cases Y : deux parcelles de `(0, 0)` au
  démarrage, plus de territoire blanc en trop) ; carte locale `IceAgeMap`
  (`land_lock` premier mot i16 à 1) relue au chargement avec
  `REBORN_SAVE_ON=1`.
- **Panneau P14** : table `19_020` (26 fiches) ; fond `30_003` et panneau
  interne `28_002` à `unit × 4/3` (HD comme le fond de P3) ; personnage
  `36_000` devant le décor à `unit` ; cartes/barres/illustrations à `unit`,
  abscisses étirées (`x × écran / 960`), libellés de carte bleus, icône avant
  le montant.
- **Contour bleu** (`0065c36c`) : la parcelle verrouillée sélectionnée est
  entourée en `0x28adff` à 50 %, dix traits par côté, tant que P14 ou sa
  confirmation est ouverte.
- **Tests** : `reborn-core::land` (5 tests : adjacence, limites, clés de
  prix, croissance/plafond, débit/refus) ; `profile::` (écriture et relecture
  `land_lock`) ; capture ignorée `land_expansion_capture` (confirmation,
  parcelle achetée, prix 10 au deuxième achat).

## Ce qui reste ouvert

Voir U086 : placement exact des widgets de P14, son `sfx_scrat_expand`,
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
