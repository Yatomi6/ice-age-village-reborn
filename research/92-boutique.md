# 92 — Fiches statiques de la boutique au repos

Dans le profil standard de [83](83-p19.md), 0055e500 parcourt les
fiches par indice croissant, 0054313c teste le mot 10 des types 1.
Voir [71](71-panneau-p13.md) pour le tronc commun, [79](79-hud-habitat.md)
pour les parents 0055332c et la translation 005536bc.

Dans 19_019, les fiches visibles 2 et 231 donnent le bas du décor
(26_002). La fiche 83, parent 95, donne le cadre entier, frame 0 de
36_002 avec le fond de la colonne. 161 à 163 dessinent les dégradés
de 28_003. 170 et 171 donnent le fond et le bord de la sélection
avant le portrait 172. 134 (identifiant 92, masque 1) forme une autre
racine à X proportionnel à la largeur. 135 à 137 la suivent. 24_004
frame 444 inclut les trois fonds et les symboles. Frame 45 pour les
boutons au repos. Les valeurs de portefeuille et les libellés de
catégorie dépendent de lecteurs distincts. Aucune valeur déduite des
captures ou du portefeuille modifié. La fiche 0 est un repère de type
FiveBytes, sans image à peindre avec le lecteur actuel.

## Libellé de la catégorie courante

004951e8 lit le mot modèle +30 en 0049526c. Avec le profil accepté par
Tutorial (offre +6c nulle) et le modèle de type 0, 0049535c puis
004953fc prennent l’entrée 0 de la table relative 01658824. 0049541c
passe la catégorie 0 à 0049437c. Après recherche dans UI+10b0, la
table 016587c0 (indice catégorie + 1) mène à 00494468. La clé 3
inscrite en UI+11f20 correspond à Mainstore_category_animals dans
les deux catalogues FR et EN.

00561270–005612b8, table relative 0165aa60, indice 173 − 150, mène
à 005a1b2c. 005a1b34–40 vérifie la visibilité de 173 (type 7,
parent 95). 005a1b44–94 traduit UI+11f20 par 0053242c et 0072f03c.
005a1bcc–005a1c0c centre le texte dans la fiche avec 00542f48,
police 0x520, palette 0, alignement 3, largeur bornée à celle de
la fiche. Ce lecteur ne donne pas les catégories inactives.
