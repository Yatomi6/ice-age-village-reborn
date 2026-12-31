# 225 · flèche de l'habitat et nom du bébé (lot `fleche-habitat-nom-bebe`)

## Nom affiché (P6 état 3 et P30)

- Le libellé n'est plus le nom brut du modèle (`ani_sloth`) mais la chaîne
  localisée de `loc_key`, colonne de `21_001`
  (`crates/reborn-formats/src/tables.rs:300`, lue par le binaire via
  `getLangString`). Clé du modèle `ani_sloth` : `ElementName_Ani_Sloth` —
  valeur « Paresseux » dans `lang/22.pak_001.bin` (FR) et « Sloth » dans
  `22.pak_000.bin` (EN). Helper `companion::species_label`, sans repli.
- **« bébé paresseux »** (essai du propriétaire) : aucune clé de nom de bébé
  n'existe dans `.LANG` FR ni EN (`ElementName_Baby_*`, `Baby %s`,
  `%s Baby`, `BabyName_*` : absents ; `OpenGraph_Desc_Baby_Ani_Sloth` est une
  description, pas un nom) ; `libiceage.so` n'a ni gabarit `%s` + « Baby » ni
  clé `*_Baby` de nom (`/baby_animal/baby_` est un chemin d'asset) ; les
  fiches type 7 de `19_030` (blobs/19_030.bin) ne portent aucun texte. La
  phrase « bébé paresseux » n'apparaît que dans la quête :
  `Quest_Task_Breeding1_Task1` = « Achète un bébé paresseux »,
  `Quest_Task_Breeding1_Task2` = « Installe un bébé paresseux ».
  Source du libellé de panneau non trouvée → U047.

## Flèche orange du pas 1 (`guide6 == 1`)

- `006faaf8..006fab30` (libiceage.so, ELF 0x5faaf8) : `00869888` projette la
  cible `+0x68` depuis `+0x240/+0x244` (Y − hauteur × `UI+0x11e50`), puis
  `006f6d24(UI+0x3b8, cible, direction 1, 0, 0, 0, 0)` pose la flèche **sans
  décalage écran** : elle est ancrée sur l'habitat et suit le pan.
- `006f6d24` (ELF 0x5f6d64..0x5f6d78) : table ELF 0x1573110 = Ghidra
  `01673110` = `[49, 52, 51, 50]` indexée par la direction, `52` au-delà.
  Direction 1 → **animation 52** de `24_004` (même animation que les pas 0
  et 2 de P0, `POINTERS` de hud.rs).
- Implémenté : `Projection::guide_target_arrow` (ancre = cible du pan
  `Pan::guide_to_habitat`) et `hud::draw_guide_pointer`
  (`GUIDE_POINTER = 52`, `guide_arrow_source`), affichée seulement à
  `guide6 == 1` ; l'animation repart de zéro à l'entrée du pas
  (`step_started`). Test `guide_pointer_points_the_habitat_only_on_step_one`.

## Enquête « bébé paresseux » (2e passe, sans changement de code)

`.LANG` FR `lang/22.pak_001.bin` parsé en entier (13 550 couples
`[len][clé][len][valeur]`, clés FR/EN identiques) :

- aucune clé de **nom** de bébé : rien sur `Baby`/`bébé` + espèce ; les seuls
  libellés « bébé » sont `MessageContextButtonComplete` = « Bébé : » (EN
  « Baby: »), `MessageContextButtonBabyReady` = « Bébé prêt »,
  `MessageBreedingMenu_Baby` = « %s » (gabarit de P30, research 73 §5),
  `MessageOpenNest` = « Nid vide » ;
- « bébé paresseux » n'apparaît que dans la narration :
  `Quest_Task_Breeding1_Task1` « Achète un bébé paresseux », `Task2`
  « Installe un bébé paresseux », `Quest_Intro_Breeding1`,
  `Quest_Intro_CompleteFamily1` ;
- `ElementName_Ani_Sloth` = « Paresseux » reste le seul nom d'espèce.

Binaire `libiceage.so` (ELF = Ghidra − 0x100000) :

- fiche 12 de P6, états 2/3 : `00589bd4` recopie le nom d'espèce rendu par
  `0073b5fc` puis le passe à `0072ea74` (localisation) à `489cb0`, avant
  `0043f500` (dessin). Le libellé est donc une clé localisée, pas une chaîne
  libre ;
- `MessageContextButtonComplete` n'est référencé que par `005b99a4`,
  `005bfd7c` et `005c38b4` (branche commune `005c2630`), pas par `00589bd4` ;
- aucune clé `ElementName_Baby_*`, aucun gabarit `%s` + « Baby » dans le
  `.so` ; les tables `21_0xx` du cache ne contiennent aucune chaîne.

Conclusion : aucune source ne donne « bébé <espèce> ». Deux affichages sont
sourcés — « Paresseux » (nom d'espèce localisé, ce qui est en place) et
« Bébé : … » (`MessageContextButtonComplete`) ; une capture de l'original
tranchérait.
