# 255 — Indicateurs de pose, orientation et zoom

Suite de [254](254-deplacement-batiments.md). Dump privé et désassemblage
ARM64 du même binaire. Le corps 007143b8 est absent du dump.

## Flèches

00714460–00714514 projette quatre milieux de côtés par 0065c0b0
(projection iso tronquée puis 00869bcc). Les demi-dimensions +248/+24c
viennent de 0073d0ec. 0071451c–007146b4 dessine les frames de /24 entrée
4 par 0078bccc, sans appliquer le zoom à la taille, avant le corps.

| Abscisse | Ordonnée | Frame | Appel |
|---|---|---|---|
| x + w/2 | y | 102 | 00714574 |
| x + w | y + h/2 | 104 | 007145e0 |
| x + w/2 | y + h | 103 | 0071464c |
| x | y + h/2 | 101 | 007146b4 |

## Rotation

004dc940 → 006f1a50 cible +a0 ou UI+468, slot +30. 0073c1ec inverse
+f1, recalcule par le slot +48 puis replace par 0073c23c à la même
origine. 0073d0ec permute les deux dimensions. 007146e4–00714764
sélectionne l'animation alternative +134 si signée positive ou nulle
pour les types 1 et 2, sinon le code de transformation 2 pour +f1=1.
0070b34c applique −1 − décalage horizontal aux occupants et 0070ca20
combine leur miroir par XOR. 006f1e9c reporte +f1 à la validation.
Le cas des routes est exclu par 004ddc94. Bouton appuyé 322, [128](128-h2-croix.md).

## Zoom

00487db0–00487dc8 initialise UI+8c4/+8c8 à 0,7 et 2,5. Contrairement
à la lecture isolée de [107](107-v1-taille.md), la limite 1,7 de
004a5bb0 exige DAT_019ac291 non nul. 0052fad0 le laisse nul sur le
profil standard DAT_01986044=1 utilisé par le client.
0052ef18 ignore un écart inférieur à 11 et multiplie le zoom initial
par le rapport des distances, puis borne le résultat. 0052f260 utilise
le plus grand écart absolu augmenté du produit du carré du plus petit
par 110, divisé par le plus grand puis décalé à droite de huit bits.

La molette est une adaptation Linux. Un cran modifie d'une rangée
de grille la hauteur visible, calculée avec GRID.full[1] et la hauteur
logique du client. Ce choix de commande ne vient pas du binaire Android.
