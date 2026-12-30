# 98 — B3, soldes à l’ouverture de P19

ARM64 fourni, adresses Ghidra. La table relative 0165aa60 de
00561290–005612b8, indices 0 à 2, résout les fiches 150 à 152
de 19_019, type 7, visibles, parent 92 (fiche 134 de [92](92-boutique.md)).

| Fiche | Branche | Lecture | Dessin par 00542f48 |
|---|---|---|---|
| 150 | 005a195c | 005fa804, UI+4d8 → +18 → +0 | 005a19b8 |
| 151 | 005a19f4 | 005faa78, UI+4d8 → +18 → +4 | 005a1a50 |
| 152 | 005a1c40 | 006099bc, 00641d24 puis 00808580(3) | 005a1c98 |

0048c838–0048c854 installe le miroir via 006f2fa0. Les appels
006f2ff4 et 006f3014 lisent les indices 0 et 1 de 00808580. Les
écritures 006f305c et 006f306c initialisent les deux cases affichées.
008080c8 initialise les cases à zéro (00808110–1c et boucle
0080812c–44), dont la case 3. Sur le profil neuf de [95](95-boutique-cartes.md),
0080834c initialise les cases 0 et 1 à 5000 et 20. Le diagnostic ne
réouvre pas P19 après l’achat. Tout futur retour devra consulter le
portefeuille actualisé et vérifier le déroulement du miroir.

Les trois appels de 00730534 en 005fa850, 005faac4 et 00609a0c
utilisent le même mode sans signe que [90](90-prix.md). Au dessin,
police 0x51b ([76](76-demarrage.md), 1_001), palette 0, alignement 3,
opacité 255, centre et largeur de chaque fiche, dans le profil latin.
