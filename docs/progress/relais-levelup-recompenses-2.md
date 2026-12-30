# Relais — `levelup-recompenses-2`

[Sources et décodage](../../research/141-levelup-recompenses-2.md).

## Liste de constat à cocher par le propriétaire

- [ ] **Fond `0` (id 24)** : ancré en `(480, 319)` à `960 × 640`, suit la
  largeur via `fl=5, prop=3`. Tous les enfants (`par=24`) suivent son delta.
- [ ] **Titre `4` + chiffre `6` (`NIVEAU 2`)** : `y=110`, frame `80` en FR,
  centré sur `width / 2` avec l'espace de la frame `1` (`36_004`).
- [ ] **Message `23` (id 15)** : `(83, 248)`, `795 × 103`, centré sur la
  largeur (`centre 480,5 ; 299,5`). Ne ferme plus le panneau au clic.
- [ ] **Fiche `25` (`MessageLevel_Number`)** : à `(-722, -410)` dans
  `19_011.bin`, jamais déplacée par `005e0850` (reste hors écran).
- [ ] **Bandeau `61` (`MessageLevelUpUnlock`)** : `(83, 364)`, `795 × 28`,
  centré juste au-dessus des cinq cases (`centre 480,5 ; 378`). Ne ferme plus
  le panneau au clic.
- [ ] **Cases `27–31` (pas de 124 px, `x = 232..728`, `y = 445/446`)** :
  bordures `0x207` pour `27–28` (gland, pièces) et `0x1f2` pour `29–31`
  (castor, bain de boue, champignon), symétriques autour de `x = 480`.
- [ ] **Icônes `49, 51, 53, 55, 57`** : `95 × 95` à `y = 397`, centrées sur
  les bordures `27–31` (ordre : gland, pièces, castor, bain de boue,
  champignon).
- [ ] **Quantités `50, 52`** : `x1` et `x60` sous les cases `27–28`
  (`y = 500`, `120 × 28`).
- [ ] **Bouton `17` + zone `18` (`MainContinue`)** : `(483, 573)` /
  `(400, 534)`, `168 × 71`. **Seule** cette zone ferme le panneau `0xb` et
  ouvre le second dialogue.

## Changements apportés

- **Correction de fermeture** dans `crates/reborn-app/src/loading/level_up.rs` :
  `FUN_00553e64` est la boucle de mise à jour (`word[7] != 0`), pas le
  gestionnaire de clic. Le callback `FUN_004d1858` n'est enregistré par
  `FUN_006563b4` que sur la fiche `17`/zone `18`. `clickable()` restreint
  désormais la fermeture à `ZONE = 18`.
- **Modèle `slot_layout()`** : encode toute la matrice `FUN_005e0850`
  (`0x5ea404..0x5eff4c`) pour `unlocks = 0..=4`, `has_feature = false/true`
  (`+b08`), le demi-pas `+62` des effectifs pairs et la garde `+954`
  (`level > 2 && state_954 < 1`).
- **Tests** : `level_up_slot_layout_matches_binary_matrix` ajouté, tests de
  composition et de zones cliquables mis à jour (`cargo test --locked -p reborn-app level_up`).

## Ce qui reste ouvert (proposition U038)

- Brancher un chargeur de police dédié pour `23_001` (`+28d8`) et `23_003`
  (`+28e8`) afin de remplacer l'atlas du HUD dans `level_up.rs`.
- Étendre `Rewards::load` (`006aea64`) aux profils avec promotions,
  modèles acquis et drapeau dino (`UI+0x11fe8`) quand la sauvegarde le
  permettra.
- Brancher le rendu des cases `+b08` (`FUN_00553a9c` / `FUN_00553c5c`) et les
  callbacks `0x4d088c..0x4d0e58` au-delà du niveau 2 (`+954`).

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
