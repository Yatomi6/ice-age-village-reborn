# 85 — Chargement de la première famille et durées d'effets

La note [82](82-file-habitat-animal.md), section « Deux effets, deux moments de débit », établit le lecteur d'effet `+0x118` : il joue une fois l'animation 2 puis l'animation 7 de `/46`, respectivement pour le premier animal et le second. Le format BSprite conserve les durées des AFrames; leur somme multipliée par le tick natif fournit la durée de cycle. Le chargement refuse les données absentes ou les animations invalides plutôt que de substituer une durée.

La progression `FirstFamily` du cœur reçoit la définition `ani_sloth` de `21_002`, les réglages indexés de `21_000` et les deux durées lues dans l'archive `/46_000`. Cette construction ne déclenche aucun événement ni interaction : elle expose seulement l'état initial sourcé au client.

Sources : `research/82-file-habitat-animal.md`; `reborn_core::anim::Timeline`; tables runtime du cache `tables/21_000.bin`, `tables/21_002.bin` et en-tête `meta/46_000.bin`. Aucun asset n'est ajouté au dépôt.

## Contrôle de pose immobile

Relecture de 006f0d04 et 006f0604 sur la bibliothèque de travail, adresses
Ghidra. Le lecteur +110 fournit l'animation, 0078b9a0 prend le rang 0 et
0078baac le rectangle 0 de cette frame dans la liste cumulative de rectangles.
Ce n'est pas le rectangle englobant. La position +264/+268 est projetée
selon [79](79-hud-habitat.md). Y reprend l'ordonnée du rectangle multipliée
par zoom et UI+11e50 puis soustrait 1,5 hauteur de la première frame,
avec troncatures séparées. X soustrait la largeur du premier bouton et
la demi-largeur du deuxième. Avance de la largeur de chaque bouton plus
10 au facteur un. 006642c0 reçoit le masque 3 et les dimensions de frame.
006f0604 dessine le fond 58 à la deuxième position, puis les boutons
latéraux et central de 24_004. États et callbacks dans [82](82-file-habitat-animal.md).

Diagnostic limité à la proposition non déplacée, sans recadrage des bords.
Le filtre de grille stricte est appliqué par first_habitat_anchor. Seule
la coche active 004dcc38. Rotation, annulation et déplacement non raccordés.
Le choix passe par FirstFamily::choose, la confirmation arme l'horloge,
et la fin de l'effet transmet 3. Arrêt du contrôle au stade Animal.
Aucune sauvegarde. La conversion tick vers ms conserve la limite U023.

## Provenance du pointeur de carte

005faf64 vérifie l'indice +9bc et l'offre dans +ff0..+ff8 avant de
lire +1008[indice de fiche] en 005fafcc–005fafd4. Une entrée nulle
interrompt ce chemin. Le nom lu à +18 est celui de cette offre.
Dans 005f1edc, hors catégorie 12 et pour une page démarrant à zéro,
le compteur source commence à -3. Le test non signé exclut les trois
premiers indices puis place la première offre non nulle de rang zéro
au slot 3 avant tout élargissement par 00608c08. Cela ne prouve pas
le tri de la liste de départ. Le singleton P13 ne conditionne pas
cette lecture. 005faecc ne gère que l'animation de retournement si
+fc0[indice] vaut 1. Le calcul du prix est appelé en 005fb99c, sans
preuve suffisante du placement du texte sur la branche étudiée.

Contrôle hors jeu du lecteur sur le cache privé effectué avec le code
Rust de chargement, offre trouvée et deux durées de cycle non nulles.
