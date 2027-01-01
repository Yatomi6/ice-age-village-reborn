# 258 — Tiroir après le guidage

005e0850 relie les fiches de 19_000 aux rappels suivants. Les numéros
des légendes sont distincts des images actives. 006f7e3c filtre les
actions pendant le tutoriel. 004e62dc replie la colonne.

| Image / légende | Rappel | Destination |
|---|---|---|
| 87 / 90 | 004d0708 → 00494228 | 00497640(0x13), [marché](104-boutique.md) |
| 85 / 86 | 00493fcc → 004cc148 | 00497640(0x1e), [nurserie](220-nurserie-clic.md) |
| 83 / 84 | 004945ec | 00497640(0xd), inventaire |
| 99 / 100 | verrou SOCIAL du profil neuf | aucune ouverture |
| 91 / 98 | 0049e3a4 | [options](257-menu.md) |

P30, 0066f1c8, premier nid libre (état 1, temps à −1) sans bébé ni
compte à rebours. 0056df28 donne la frame 1 du nid vide. 19_030,
croix 3. L'animation de guidage ne fait pas partie du panneau.

P13, 005e0850, 19_013, croix 48 (00513dc4), onglet 52 →
0049409c → P21. 19_021, onglet 32 → 00526870 → P13, croix 3
→ 004cbe6c. 005806d8, 00580818, 00574c08 et 005609a4 donnent les
clés des deux onglets. Police +28e8 selon [76](76-demarrage.md).
005e0850 change la frame de 45 en 1 sur le profil standard P21.
005540c4, cas 21, zone 38, distance X40 − X39, déplacement limité
à 100 par mise à jour, bascule à mi-distance, index +1158, décalage
+85c. 00831434 et 00831508 lisent les membres dans l'ordre des
emplacements. 00831a68 et 00831a60 donnent les deux montants
(00574f74, 005753b0). Voir [31](31-collections-evenements.md) pour
le filtre des modèles de 21_012. Les fiches 5 à 23 sont hors écran,
recentrage du gabarit 5 sur le rectangle 40 et des textes 21 sur
les cartes 6 à 9 déduit des coordonnées relatives, à confirmer.

Vérification ELF du gabarit. Table de sauts 0165abac, 00574de0 à
00574e30 → 005436e0 sur 39/40/41, clip 42 et déplacement relatif
à 5. 00543834 et 00543a7c lisent le nom (1_002) et la description
(1_000). 00543b40 → 0053fd04, décalage −75 si trois membres, pas
X7 − X6, rangs 0,1,2,−1 et permutation des deux derniers membres de
collect_05. Nom du modèle sur 21, slot 0x520, image sur 23, animation
+12e augmentée de 2, première pose et rectangle 1 par 00543434.
0057487c et 00575374 dessinent les frames 84 et 0 à demi-échelle
aux fiches 52 et 51. P30 croix confirmée par 00518bbc.

[117](117-p6-croix.md), 006e1844, indices
1,4,6 de /36, donc 606 à 1,33. P13 fiche 58 et P21 fiche 45
prennent la frame 1 par 005e0850. Les onglets 00560978, 00574bdc,
005806ac et les titres des modèles (0053fd04, slot 0x520) utilisent
la palette 1 standard (0053f910). Les boutons 83,85,99 suivent le
même ancrage droit que leurs légendes sur 19_000 (parent 80).
Les récompenses (00574a2c, 005752a4, 005756c8) utilisent aussi la
palette 1, slot 0x51c. Le titre sur la bande orange est blanc après
son ombre (00543998).

## Grille libre de la boutique

005540c4, cas 19, fiches 143 et 144, calcule le déplacement vertical
du pointeur borné à ±100, le cumule dans +848 et redistribue les
cartes via 005f1edc par trois à chaque pas Y32 − Y9. Au repos,
borne haute 50 et basse 0 sur la dernière fenêtre. Voir [104](104-boutique.md)
pour les ancres et le filtre, [124](124-boutique-compteur.md) pour le
niveau. Ici seuls les animaux disponibles sont chargés, sans offres
verrouillées ni ressort en fin de liste. Les fiches 2 et 231 de P19
utilisent la variante AMZ de 26_002, également référencée en 1 et 58
de P13 et 1 et 57 de P21.
