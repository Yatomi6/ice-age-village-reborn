# 205 — B4 : passes natives autour de P19

## Sources et constats

- Dump privé `~/tmp/reborn-exports/all.txt` : `00494228` appelle dans cet ordre `004cff30`, `004d0208`, puis `00497640(..., 0x13, ...)`. `004cff30` libère des entrées de liste ; `004d0208` traite notamment `MessageBuildingNotConnected` ; `00497640` initialise le panneau `0x13`. Aucun de ces corps ne peint le fond.
- `004cff30` a deux appelants : `00494228` et `0051ad10`. Dans `0051ad10`, la branche qui l'appelle choisit ensuite un index puis appelle `0049437c` ; c'est un chemin de sélection, pas une passe de décor.
- Le rendu natif est distinct : `0052adb0` ouvre le bras boutique quand `UI+0x1204f` est levé et `UI+0x11fe8` nul. Ce bras saute les tuiles de `0066338c` et `0052ba68` (terrain/parcelles), puis appelle `0052b70c`.
- `0052b70c` prend `/58`, entrée 6 (`58_006`, sprite 606) et répète l'eau ; l'ouverture de P19 sélectionne l'animation 2, frame 32. La liste triée est dessinée par-dessus avant la pile des panneaux. Sources détaillées : [133](133-b4-fond-boutique.md), [140](140-b4-fond-image.md), [152](152-b4-fond-zoom-3.md).
- `village.rs:1577–1641` suit ce chemin : en `Stage::Market`, il dessine l'eau 606 et ne parcourt pas `ground_frames` ni `plot_layers`. Ces boucles correspondent à des couches que le chemin natif saute aussi ; les ajouter en boutique serait contraire à la source.
- Le clear natif `0073f208` est uniforme, RGB `(41, 173, 255)` ; `village.rs` utilise la même couleur `SKY`. La mesure de la capture Waydroid dans [198](198-b4-fond-boutique-mesure.md) relève cependant un ciel variable, un nuage (`x≈1800, y≈400`) et neige/rochers dès `y≈990`. Aucun des appels étudiés ni asset identifié ne relie ces pixels à une passe native précise. Les objets visibles sous le bord de P19 dans [152](152-b4-fond-zoom-3.md) ne suffisent pas à attribuer la bordure mesurée.

## Cadrage mesuré

- Zone active mesurée : `1863 × 1048` px ; hauteur de référence : `640`. Le facteur est `1048 / 640 = 1,6375`.
- Avec cette largeur active, la formule Rust `size[0] × 640 / size[1]` donne `1137,71` unités, donc environ `1138` (le cast `as u32` tronque à `1137` si `size[0] = 1863`). La projection du cadre P19 `924 × 555` vaut `1513,05 × 908,81` px ; `y=57` devient `93,34` px et l'origine d'eau `y=327` devient `535,46` px. Ces valeurs concordent avec la mesure à ±15 px.
- La formule de `village.rs` est donc cohérente avec le cadrage mesuré ; aucune modification de largeur ou de zoom n'est justifiée par cet écart.

## Conclusion et inconnue

- **Aucun calque ajouté.** Les fonctions demandées expliquent l'ouverture/sélection de P19, pas le ciel, le nuage ni la bordure périphérique. Les sources disponibles prescrivent déjà l'eau et l'omission du terrain/parcelles en boutique ; `village.rs` est cohérent sur ce point. L'écart entre la capture et la composition décrite par le dump reste ouvert.
- Entrée à proposer à l'intégrateur : **U045 — Boutique / décor périphérique**. Identifier la passe et les assets qui produisent le ciel non uniforme, le nuage et la neige/les rochers visibles dans la capture Waydroid du 30 décembre, et expliquer leur différence avec le clear uniforme `0073f208` et le bras boutique de `0052adb0`. Preuve nécessaire : fonction/branche et asset de l'APK, puis comparaison propriétaire. Ne pas réutiliser U044, déjà affecté à la caméra du tutoriel.

## Vérification

- `cargo test --locked -p reborn-app loading::village` : 70 passés, 0 échec.
- Aucune capture ni asset propriétaire ajouté au dépôt. L'essai visuel du propriétaire reste nécessaire ; aucune modification de rendu n'a été faite faute de source pour les pixels divergents.