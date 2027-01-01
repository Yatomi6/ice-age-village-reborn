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

## Nurserie libre du premier habitat

0067032c compte en +b0 la famille à quatre et en +b4 celle à deux
ou trois sans nid occupé par cette espèce. [73](73-panneau-p30.md)
§4–5 et les bras 00584b90, 005845dc, 00584744, 005848e0,
00584c54 donnent les textes de 26 à 30. 0066f1c8 active 8 et,
si +b4 positif, 47 pour le premier nid libre. 0066fec4 → 00670b24
ouvre P19, 00622554 construit une seule catégorie visible (3,9).
0049437c, 00621a90 cas 9, 006aea64 paramètre 6, 006adef0 filtrent
les familles disponibles. Sur ce profil, seul l'habitat du tutoriel
peut l'être. 004d5a1c applique aussi cette vérification au marché
ordinaire, appelle 0049ab18 puis 0049ac34. Les trois clés 798 à 800
de 21_000 ont la même valeur dans le cache contrôlé. Prix calculé
selon l'état +ec et [212](212-tuto-achat-bebe-3.md). 004d6634 appelle
00670858 puis, si succès, 004d1118, 008085cc, 00497640(30). Pour
le premier œuf, reprendre [229](229-nurserie-fin.md) sans flèche.

0066feac et 0066feb8 enregistrent le nid choisi à +bc. 00672ff8
compte les verrous +d8, deux → réglage 33, un → 34. 008087d0
vérifie le solde de glands. Hors connexion (00749c88 faux), P3
type 0 avec MessageIAP_Popup_ConnectionFailedCash et le manque
+9cc, 006744f8. Sinon avec assez de glands, P3 type 1 avec
MessageBreedingMenu_Unlock2, MessageCashConfirmCancel/Yes. 00518dbc
et 00518f98 revérifient avant débit par 008085cc puis 00518efc
efface le verrou, l'espèce et remet les trois temps à −1.
006f36cc → 006f4858 → 006f4ae8, type 0 garde 18,19,21
(005e0850, 0165b580[0] = 0), type 1 garde 3,6,7. 0049b974
ferme la notification de type 0 en 0049c198. Aucune opération réseau.

Pour P3 à gauche, 005f26d8 recale ensemble les fiches 17 à 21.
La 19 ne contient que la pointe (voir [193](193-quete-dialogue-sid-3.md)).
Le fond sous le texte 21 est la fiche 17 de 19_003, planche 202 HD,
image 67 hors branche spéciale +99 de 005e0850 cas 3.

Précision après contrôle du dessin ELF 00576124–00576174. La fiche
17 fournit l'ancre, la 20 l'abscisse de la flèche +1758. Le dessin
effectif est 00619f8c comme pour [P55](78-dialogue-p55.md), images
58 à 60 de 28_002, flèche animée et 00543028 en 0x51a palette 0.

## Sortie de la réunion P2

Correction de [229](229-nurserie-fin.md) pour le profil hors ligne.
005e0850 cas 2 désactive 10 et 12, active 11 et 14, masque 13 et 15.
Le rappel 0049cae8 ferme P2. 0165ac88[14−5] → 00570470, MainContinue,
005e0050 slot 51c palette 0 centré, sans largeur imposée. 00570388
titre 51d palette 0, 00570660 description 51a palette 1 standard.
La vignette 5 en 00562058 consulte 00665f6c et 006660c8 sur +4f0.

Pour le modèle du premier habitat sans variante, [10](10-ghidra-element-tables.md)
et 0057f180–0057f288 donnent la pose 0 de l'animation du bâtiment,
rectangle 1 centré en bas de 5. 00580034–0058019c, rapport minimal
multiplié par 0,9 (01658734), ce modèle ne figure pas parmi les six
exceptions. 005801b4–00580330 parcourt quatre modules dans l'ordre,
ajoute leurs décalages mis à l'échelle et tronqués au bas de la zone.
Planche +12c, pose 0, indices +12e augmentés de 2, 2, 0, 0.
