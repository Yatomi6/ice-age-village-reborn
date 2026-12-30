# Relais — `levelup-couverture`

[Sources et décodage](../../research/151-levelup-couverture.md).

## Retour propriétaire traité

> « C'est bon pour les **étincelles**, mais **l'UI ne couvre pas comme il
> faut**, et **il n'y a pas toutes les autres animations**. »

### 1. La couverture

`FUN_0054313c` étire un sprite dont `word[28]` porte le bit 0
(largeur, `UI+0x824 = DAT_01986960 / 960`) ou le bit 1 (hauteur,
`UI+0x828 = DAT_0198695c / 640`) — facteurs posés par `004c135c` à chaque
chargement de table. Dans `19_011.bin`, **seule la fiche 0** (fond `30_001`
frame 0, `783 × 591`, `word[28] = 3`) les porte : le fond était donc dessiné à
l'échelle 1 dans notre client, soit 68,9 % de la largeur d'un écran 16:9 au
lieu de 81,5 %.

- `level_up.rs` : nouvelle fonction `stretch()` et application dans
  `LevelUp::draw` (`scale = unit * stretch(...)`, offsets de fmodule compris
  comme dans `0078bdb4`/`0078bf88`, donc fond centré sur son ancre).
- Vérifié aussi qu'il n'y a **pas** de voile pour `0x0b` dans `005f68d0` (le
  rectangle plein écran ne concerne que `0x1e`, `0x2c`, `0x39`) et que P19 n'a
  pas d'image plein écran peinte ([133](../../research/133-b4-fond-boutique.md)).
- Test : `level_up_background_stretches_to_the_logical_canvas`.

### 2. Les animations

- Sémantique confirmée sur `004c135c` + `00553e64` + `0078bdb4` : pour une
  fiche à `word[7] >= 0`, `word[6]` est remis à 0 au chargement et devient
  l'indice d'aframe ; `frame = aframes[first_aframe + word[6]].frame`, durée
  `aframe.time × 40 ms`. Notre `anim_frame()` fait la même chose en direct.
- Les **onze** fiches 62–72 reçoivent chacune leur animation (2, 3, 4, 5 ou 6)
  et toutes bouclent (`word[24] = 1`). Tests ajoutés :
  `level_up_every_sparkle_fichier_gets_its_animation`,
  `level_up_sparkle_cycle_crosses_the_empty_rest_frame` (cycle de 2240 ms,
  frame vide traversée sans arrêt).
- **Aucune autre fiche du panneau n'est animée dans la source** : bouton 17
  (`28_000`), titre et chiffres 4–7 (`36_004`), planche 9 (`28_002`), bordures
  26–32 (`24_004`) ont tous `word[7] = -1`, et `005e0850` cas `0xb` n'écrit
  jamais `word[7]`. Les objets d'interface créés pour `word[9] > 0` ne portent
  pas d'animation (`00553e64` les ignore).
- **Rien de codé pour le reste** : proposition d'entrée `UNKNOWNS` pour
  l'intégrateur — « animations du panneau 0xb autres que les fiches 62–72 :
  aucune source dans `19_011`, `005e0850` cas 0xb, `0054313c`, `0055e1c8` ».

## Commandes

```bash
cargo test --locked -p reborn-app level_up   # 19 tests, dont 3 nouveaux
./dev check                                   # garde-fous, build, Clippy, Python
```

## Reste ouvert

- Textes du panneau sans fondu (`0053f500` ne cite pas `UI+0x81c`), inchangé.
- `table_ratio` (`004bfe7c`) des paquets `24`, `28`, `30`, `36` non extrait
  (U038).
- Le compteur de fondu du client avance par pas de `min(dt, 50)` ms
  (`0049d4c8`) : notre alpha suit directement le temps écoulé. Écart sans
  effet à cadence normale.

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Ce qu'il doit voir : le panneau de montée de niveau **plus large** (le fond
`30_001` suit la largeur logique de l'écran : 81 % au lieu de 69 % en 16:9),
les onze étincelles qui clignotent en boucle avec leurs durées propres, le
fondu d'ouverture de 350 ms, et toujours rien d'autre qui s'anime (aucune
animation d'une autre fiche n'existe dans la table).
