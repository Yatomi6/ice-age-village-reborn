# Cartes, équipage et repères du village

Lecture du dump ARM64 et du désassemblage local. Les adresses suivent Ghidra.

* 004bba68 filtre aux maxima inclus 41, 55, 69 et 97. 004bac50 et
  004c8204 retrouvent les anciens côtés 42, 56, 70. Avec les parcelles
  7 × 14 de 0050f44c, les plafonds comprennent les parcelles initiales.
* 0052adb0 → 0052b988 remplace le pavage initial par 0052b70c puis les
  images 55 à 57 de 17_000 en (-2,-2). Coins de 00662980 et 00663794,
  dernière bande de la carte 4 par 0066348c. Facteur de scène 0,5.
* 0071c2d8, 0071c998 et 0071cbac associent au navire quatre animations
  (3,1,5,7) puis l'image 8 au premier module de la coque courante.
  0071c84c passe à l'animation 18 au niveau 30.
* Correction de l'interprétation de la recherche 245. En 0070bdd0 les
  deux éléments de 00665f6c sont des sprites. 0078baac donne le rectangle
  du bâtiment, 0078b8e8 les ordonnées des modules 0 et 1. Y ajouter
  l'ordonnée du module 1 (0 si unique) du premier cadre de l'animation
  v12e + 2 sur v12c puis retenir le minimum avec le rectangle.
  0070d28c et 00714b4c appliquent zoom × 0,5 aux métriques du monde.
  0073dc34 impose un zoom strictement supérieur à 0,85.
* 00712080 impose un dépassement strict du délai de croissance. 00712240
  réserve le tirage du gland au dernier coup. 006757b0 avance l'échéance
  précédente même lorsque le plafond empêche la création.
* Choix demandé pour le niveau 11, en complément de la file de 00507fac
  (recherche 282). Donner priorité à la transition et laisser finir la
  piste 604 avant de remplacer la carte. La barrière de fin de piste est
  un choix de synchronisation du client, pas un délai extrait.

00712cec (ELF 612d0c, 612d70, 612db4) garde le corps tant que +2a0 est
nul puis dessine séparément l'effet +2b8. 00712240 réduit l'animation
du corps dès le coup partiel. 0073c23c projette le coin de l'empreinte
1 × 1. La pastille permanente ajoutée dans bb47c0e ne figure pas dans
cette passe. Sur les fenêtres Linux qui dépassent les coins de la carte,
on continue les mêmes tuiles d'eau en gardant la phase de 0052b70c.

00712240 transmet à 004e15ac le type 0 avec ramassage automatique
pour les pièces et le type 1 sans ce bit pour les glands. Reprise de
la recherche 260. La table 016746c0 à l'indice 1 mène à 0071ffa0
(animation 16). 0071f5a0 donne la fiche P0 60 pour ce trajet.
Le centre vient de 0073dc98. Pour la molette, Miniquad 0.4.11 transmet
la distance Wayland brute et Macroquad retient le dernier événement.
Le client limite ce déplacement à un cran par événement pour retrouver
le pas X11 de la recherche 255 sans amplifier les fractions de cran.

Vérification de la branche spécifique de pose. **006759f0** écrit
directement les deux coordonnées projetées par 0065bfd0 et 0065c000,
sans passer par 0073c23c. 00675c14 tire la parcelle, Y puis X via
0072ac1c, retranche une case par axe puis passe par 0065c030 et
0065c044. 006759f0 inverse cette projection et appelle une fois
0065d4f0. Après rattrapage, 00675ba8 recale l'intervalle sur maintenant.

Avant le tirage du gland, 00675f74 compare 100 × 0072ac1c aux clés
301 à 303 (paliers 299 et 300). Si le test inclusif réussit, 00712240
émet uniquement le type 4 pour la quantité 304. Les tables 016746c0 et
016746f8 mènent à 0071fffc (animation 17) et 00720da0 (00720e04 puis
008085cc, solde 2). Destination P0 16 selon 0071f5a0. La troisième
case du portefeuille du client correspond au solde natif 3 (recherche
98). Garder séparément le solde 2, sans le convertir en cœurs ni en XP.
