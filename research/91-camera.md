# 91 — Caméra et apparition des deux occupants

Complément aux notes [82](82-file-habitat-animal.md) et
[86](86-consigne-animal.md), libiceage.so ARM64, profil de départ.

004dd404 et 004e2e64 arment 0070bd80. Après le premier décompte,
0070a4c0–0070a4ec demande à 008697e0 le pivot moins une hauteur
de module de rang 4 (0078b968) fois UI+11e50. Les flottants
01658688/90/94 valent 2,2, 50 et 0,4. 00869888 utilise 00739b88
(distance au carré) et démarre si la distance atteint 50. 00869948
refuse le zoom si l'écart est inférieur à 0,4. Entre les deux achats,
006fb640–006fb678 demande un mouvement sans seuil avec 1,5 hauteur.
008699fc interpole depuis la position courante et conserve le dernier
échantillon strictement avant 1000 ms, comme pour le zoom de P55.

Sur la proposition (8,3), pivot (120,228), centre de pose (120,132),
hauteur convertie 223, facteur 0,5. Le premier écart de 15,5 ne passe
pas le seuil. La consigne Animal vise Y=60,75. L'achat suivant vise
Y=116,5, soit un mouvement si le premier a suffisamment avancé.
Le test tactile et la flèche doivent suivre le même centre à chaque image.

0070cbb0 appelle 0070c830 sur les rangs 1 à 4. Jusqu’au passage
par 0070a524, le rang suivant n'est dessiné que si 006704f8 ou
00670618 trouve le nom en état 2 ou 3 dans le gestionnaire 00643ad8.
Ce sont les prédicats de [29](29-familles-elevage.md), sans preuve
de cet état lors des deux achats. 0070a9a0 démarre l'animation
d'arrivée. La visibilité dès le clic reste à expliquer.
