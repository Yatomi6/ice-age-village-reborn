# 229 — Confirmation du premier nid
00670858 copie +ec en durée (+18), +90 reçoit le prix signé. 00671f6c affiche max(1, tronc(secondes restantes^0,57692 × 0,0333)) hors gratuité.
00672b88 plafonne par 004929b8(0x25), annule à échéance ou si 0081de64 et UI+a31 et UI+ab9. 004e5130 (Breeding1) pose +ab9, 006f8930 cas 6 pose +a31 en sortie commune.
0081de64 dépend de +17, +c, +15 et (UI+4c0)+35d. Sans relevé de ces octets, le minimum de 1 ne prouve pas le débit en guide.
005190d8 → 00672b88 contrôle 008087d0(1,−prix), débite 008085cc(1,−prix,1), écrit 5 en +c0 et maintenant − durée au départ du nid, puis 0066f1c8(1).

## Sortie et consignes

- 19_030 ligne 0, mots 5/6 = 303/0 et mot 28 = 3. Même fond et mêmes bits que P55. 0054313c et 004c135c étirent le repère sur les deux axes ([151](151-levelup-couverture.md)). Hauteur logique fixe de 640.
- 0066f1c8 recale le départ en état 5 et installe 0066fee8 au premier nid prêt. 00670e74 demande plus de 449 ms depuis UI+a48, une famille présente, état différent de 1 et 4, sans P31. 006807c0 ferme P30 puis ouvre P54. Événement 11 de pose dans 00709fec ([178](178-tuto-avancement-2.md)).
- 01673260 donne 21 puis 66 et 66. 004e6ff8 émet 21 après fermeture de P9. 006fa838 saute de 8 à 10 si +2d est nul (00801540 cherche 16). 006fa984 et 006fab60 passent TutorialsUP23_Currency_Popup1 puis Popup2 à 006f6804 (consigne P0), flèche direction 0, fiches 1 et 3, Y + 20. 00530348 émet 66 au relâchement.
- 01673110[0] = animation 49. Dans la prévisualisation market, l’essai demandé des deux répliques sélectionne la branche +2d active. Il ne prouve pas la valeur de cette option sur l’appareil.

## Durées, paiement et éclosion jouable

- [29](29-familles-elevage.md), 00670858 et 0066f1c8 confirment 21_001 ints[1,2] comme durées en ms. 00561fbc lit la fiche 31, UntilRdy puis TimeTilSick. 00671f6c et 00672b88 utilisent les secondes restantes et 21_000[37]. Pour le profil payant demandé, le premier nid donne 1 avant échéance, 0 à échéance.
- 006807c0 ouvre P54, archive /40 index 1. 0067fe68 lit 19_054, ligne 1 pour l’œuf et 8 pour la zone du geste. 00682ff4 utilise MessageBreedingMenu_EggHatching_Info et la ligne 10. 00682998 peint la ligne 0 en premier.
- 00681a18 teste le déplacement au carré contre 50² et la zone. 00681c94, 00681cf0 et 00681d3c changent de régime (500, 0,12, 900), multiplicateurs 1 puis 21_000[201..204,279]. 00680f38 cumule le temps pondéré, 00681db8 divise par le quart de 21_000[200]. 00681ed0 sélectionne les animations 2 à 5. 00681904 attend la clé 320, passe à 6 puis monte l'opacité selon la clé 295. Seul 00680cdc état 6 appelle 0067172c et ferme P54.
- 00681a18 (+108) borne la distance au carré à 100² (+1b0), seuil 50 (+1a4), maintien 300 ms (+1a8). 00681c94 multiplie cette distance au carré par 0,12 et le delta en secondes. 00681ed0 applique +13c (0,9) au temps d’animation.

## Soldes, jauge et retour de P54

- 00526f88 lignes 113–133 appelle 008085cc pour 1 puis 0. Le [barème P11](138-levelup-recompenses.md) déjà affiché doit entrer dans les soldes au passage au niveau 2. 00561fbc lit la police 0x51f (1_005), palette du nid +cc, 1 pour le profil standard (0066f1c8, 0053f910). Le rendu blanc de 1_000 ignorait les deux sélections.
- 00682b00 peint 19_054/2 puis limite /3 à la largeur de /9 multipliée par +104 (00680f38). À réussite, /5 et EggHatching_Success en /11. 00681d3c, 00681074, 00683418 utilisent les clés 205 à 208, 306, 318, 319, la zone 12 et /24 entrée 0 frame 1. 00680cdc état 6 crédite +168 en pièces.
- 0067172c vide le nid et arme 0070bd80. [81](81-marche-placement.md) et 00709fec imposent deux délais puis la fin de /46 entrée 0, animation 2 hors état 2. Alors seulement événement 11 et, si état 4, événement 12 et P2. Le passage direct aux consignes de devises sans événement 21 était erroné.

- 00709b84 incrémente 3 à 4, puis 00709fec attend la fin de l’effet avant 006c6428(11), 006c6428(12) et 00497640(2). 0056201c, table 0165ac88, lignes 6, 7 et 13 de 19_002 vers 00570388, 00570660 et 00570290. Titre, description et MainContinue en 01660041, 0166005d et 016600b7. Bouton actif 10. Les consignes de devise attendent la fermeture de P9.

## Correction après essai du premier bébé

- L’essai propriétaire demande la progression automatique. 00680cdc cas 2 avec +1d9 nul passe au cas 3 sans geste. 00680f38 avance à vitesse 1 au repos. 00682418 accepte un segment traversant la zone 8 même avec les deux extrémités à l’extérieur. 00681a18 utilise les points successifs et la distance au carré plafonnée. Le maintien de 300 ms conserve le geste. Retenir son amplitude maximale dans cet intervalle est une adaptation de sensibilité demandée.
- Capture privée P54 et /40 entrée 1, frame 3. La dernière colonne du module répété de largeur 28 est sombre. Conserver les extrémités et étirer l’intérieur du module central sans sa colonne de bord. Aucun changement de texture.
- 00709fec, 00709b84. La [déduction de 204](204-tuto-achat-bebe-2.md) comptait deux fois le premier adulte. Le rendu de village.rs (draw_residents, effet 7) donne bien deux membres après le compagnon. Premier bébé → trois, type 11. Le type 12 et P2 exigent quatre membres. 006c70fc → 006cb6ac → 00497640(9,1,1) à la fin de Breeding1 dans le village. [23](23-quest-rewards.md) documente 006cb96c. Voir 0056259c et 00565b24 pour les fiches du panneau 19_009.
- 0165a4dc, P9 : ligne 3 → 00565b54, loc_title (+90). Ligne 4 → 00578140 puis 0058cda0 hors pub, loc_end (+c0). Lignes 5 et 7 → 00577f00 et 00577ddc (Quest_Reward et MainOKLabel). 00577d2c et 0057828c dessinent les montants 12 et 14. 004e6ff8 émet 21 après fermeture. La prévisualisation garde la branche de devises activée précédemment.
