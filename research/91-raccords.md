# 91 — Raccords du village de départ

Dans libiceage.so ARM64, 004bc390 termine le chargement par 004dee10.
Cette boucle lit les modèles de la liste à +1de8 et sélectionne le couple
(type, sous-type) (2,2) en 004dee44–004dee70. Le constructeur 00721138
et la pose 007211a0 passent les drapeaux de la route à la grille.
0073d658 appelle 0073d4b0 avec le masque 0x800, testé par 0065d0d4.
0073d708–0073d7fc compte les voisins à partir des coordonnées signées
de +e0. Une occurrence exacte active le bit correspondant.

| Déplacement | Valeur |
|---|---|
| (0,−1) | 8 |
| (+1,0) | 4 |
| (0,+1) | 2 |
| (−1,0) | 1 |

0073d800–0073d838 passe ce nombre directement à 0085664c. Monde standard
(UI+11fe8 nul) et modèle ordinaire uniquement. Les variantes +16, +32,
+64 concernent l’autre monde ou les deux comparaisons de noms en
004dee50–004deea8 (chaînes 0165fd57 et 0165fd69). Pour le profil
start.data, seul env_road correspond à (2,2), sur une case, atlas 46_002
de 21_001. Les seize animations concernées ont chacune une seule image.
Le tronçon horizontal en coordonnées de grille donne 5, le coude en
(7,6) donne 9 et le second tronçon donne 10. Les extrémités donnent 4
et 2. La valeur initiale du modèle est donc remplacée après chargement.
