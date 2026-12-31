# Relais niveau 2 — capture du panneau 0xb

Test ignoré hors cache. Depuis le worktree, lancer
`REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/niv231.png bash tools/agent.sh env cargo test --locked -p reborn-app level_up_capture -- --ignored`.
Le tampon graphique du panneau seul est lu à 400 ms, sans village ni P0.
Référence de 228 recadrée à 1863 × 1048. Coordonnées locales x,y et dimensions en pixels.
Masques orange (R > 210, 90 < G < 180, B < 100), vert (G > 140, G > R, B < 90).
Cartes et éclats relevés visuellement à environ 5 px près, recouvrements compris.

| Élément | Référence | Avant | Δ x,y |
|---|---|---|---|
| Cadre | 205,364 1455×652 | 356,560 170×166 | +151,+196 |
| LEVEL | 533,178 597×164 | 568,219 556×114 | +35,+41 |
| 2 | 1213,178 123×164 | 1261,225 87×106 | +48,+47 |
| Carte 1 | 435,639 178×166 | 436,639 178×166 + cadre parasite | +1,0 |
| Carte 2 | 639,639 178×166 | 639,639 178×166 | 0,0 |
| Carte 3 | 843,639 178×166 | 843,639 179×166 | 0,0 |
| Carte 4 | 1045,639 179×166 | 1046,639 179×166 | +1,0 |
| Carte 5 | 1248,637 179×166 | 1249,637 179×167 | +1,0 |
| CONTINUE | 733,879 395×104 | 537,827 381×92 | −196,−52 |
| Éclat haut gauche | 230,400 80×108 | 1154,145 ≈100×155 | +924,−255 |
| Éclat bas | 596,723 58×94 | 1051,290 ≈90×125 | +455,−433 |

Les bandes sont des coins, sauf les étoiles du fond (origine et taille). Le produit par unit est correct.
Le décor est calé sur les repères du cliché et du premier rendu (museau, reflet, sommet de la porte).
Le reflet passe de (239,154) à (980,105), le museau de x ≈ 136 à 830 et le sommet de y ≈ 112 à 20.

## Recalage

Les origines internes sont maintenant soustraites dans fit_frame. Les boîtes des frames incluent contour et ombre.
Sur la deuxième capture, le mot mesure 598 × 166 à (532,178), le cadre blanc commence vers (211,370).
Les cinq bords gauches des cartes passent à 436,639,843,1046,1249. Les rectangles blancs artificiels sont retirés.
Le décor extrapolé des repères a pour coins environ (−128,−101) et (1991,1163). Le vert mesuré à x 727 a ensuite été décalé de 6 px.
La zone active et le libellé utilisent le vert seul. La typographie du bouton reste plus fine.

## Étoiles et limites à reporter dans UNKNOWNS

Rejouer le test avec `REBORN_TEST_MS=760` pour voir les cinq branches et contrôler les 14 centres bleus.
À 400 ms les étoiles sont de profil, toutes ensemble. Le décor masquait notamment le bord gauche.
Les bornes de chaque pose de 36_004 sont maintenant recentrées dans la boîte après dessin du décor.
À 760 ms les étincelles blanches apparaissent près de (285,475) et (630,775), comme sur le cliché.
Leur phase explique le fort écart à 400 ms. Aucun lien prouvé avec le halo de widget.

- 14 boîtes seulement, positions fixes et poses synchrones. Nombre total, répartition, phases et vitesse verticale des animations 9–11 inconnus.
- Fond bleu 1424 × 605, émetteur inconnu. Halo séparé de 8 quads, côté 2 × DAT_019ac320 (8 écrivains), texture UI+0xb60 inconnue.
- Calage contrôlé sur le niveau 2 anglais uniquement. Pas de comparaison en mouvement ni d’essai propriétaire dans le parcours complet.

Le tampon brut est lu depuis le bas, contrairement au PNG exporté. Au dernier contrôle à 760 ms, le masque vert donne (733,879) 395 × 104, le mot (532,178) 598 × 166 et le chiffre (1206,178) 140 × 165. Le masque du chiffre inclut une partie du décor.

## Reprise après essai du propriétaire — émetteur identifié

Les 14 boîtes étaient une photographie d’une vague en cours. Elles ne décrivent ni la distribution ni le mouvement.
Le cas 0xb de 005540c4 (dump 303698, appel 00554c28) met à jour le singleton 00642cf4, dont le constructeur 006ab62c charge /36 index 4 et lit les fiches 2 et 3 de 19_011 via 004db290 (champs 2,3,5,6). 005f082c arme le compteur à 500 ms. 006abda8 teste le signe avant de soustraire le pas UI+0xcc0, émet des deux côtés si négatif et réarme à 4000 ms.
006ac30c rend deux flottants (ARM64 s0 et s1, le second manque dans le dump). Les cinq tirages par particule sont x et y dans la zone, animation, vitesse horizontale et vitesse verticale. 006abe00 émet dans l’ordre 20 animations 19–20, 20 animations 9–11 et 25 animations 12–18 par côté, fiche 2 puis 3. 00729820 sème le générateur à l’heure Unix en ms, 007297f4 et 0072ac14 donnent le tirage.
006abbd0 retire les centres sous −50 en y avant mouvement. Vitesse verticale −100 à −219 unités/s. Vitesse horizontale signée 5 à 9 plus dérive initiale ±1 augmentée de ±5/s avant déplacement. 008569e8 reçoit la partie entière du pas multiplié par |vy|/160. Le lecteur 00856494 initialise +0x30 à 33, utilisé par 008568e8. Appel de dessin à 005b74d8 vers 006ac1d8.

## Vérification de la reprise

005536bc et 00553938 ajustent les fiches dans UI+0x1190 avant lecture par 004db290. Les indicateurs 8 et 10 des deux zones fixent notamment la seconde au bord droit. La lecture des seules coordonnées brutes décalait la vague droite de 177 unités vers le centre à 1137 × 640.
Les captures privées à 450, 1400, 3800 et 5400 ms remplacent le contrôle historique des 14 centres fixes. Utiliser REBORN_TEST_MS pour choisir le temps, le test simule des pas de 16 ms. En jeu le pas est celui de l’horloge du panneau. Test ciblé avec cargo test --locked -p reborn-app level_up.
L’inconnue sur le mouvement des étoiles est levée. Le générateur est local au panneau, sans synchronisation des tirages des autres systèmes. La suite exacte des positions et la cadence du téléphone ne sont pas reproduites à l’identique. L’essai propriétaire reste ouvert.
