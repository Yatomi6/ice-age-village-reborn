# 259 — Boutique du village libre

## Catalogue et seuils

Le filtre « déjà débloqué » de [104](104-boutique.md) ne vaut que pour
les premières cartes guidées. En P19 libre la grille et le compteur
[124](124-boutique-compteur.md) partagent la liste de 00621a90.
006aea64, 006ae098 et 006afecc gardent aussi les niveaux futurs,
avec les offres accessibles en premier. +64 est un seuil signé.
006ae7b0 lit les paliers 817 à 822 et les plafonds 824 à 830,
appliqués sous 823 sans déblocage anticipé. 006ae924 compare le prix
pièces à 834 puis 835 jusqu'aux paliers inclus 831 et 832. 006ae9c4
compare +48 à 841 puis 842 sous les paliers stricts 838 et 839.
Les limites de prix concernent les seuils nuls du profil standard.
Le profil de niveau 2 du cache atteint le plafond 20. Un catalogue
contenant tous les mondes ou les offres au-delà du plafond serait différent.

00621a90 branche ordinaire lit le type +30 de 21_001 (0,1,2), hors
monnaie 3. Cas 7 demande le type 3, cas 10 filtre la monnaie 3.
Le volet social reste indisponible sur demande. Cas 8 fusionne par
nom les résultats 0x115c de 006aea64. Pour les modèles ordinaires
non possédés, la seconde requête conserve +64 au plus égal au niveau,
+6c nul et +63 nul. Les offres distantes et exceptions événementielles
ne sont pas établies ici.

## Colonne et dessins

005f75ac remplit la fenêtre à partir de la catégorie choisie moins
deux, sans bouclage. Fiches 84 à 89 et 173, portrait 172,
[92](92-boutique.md). 005fae28 et 005a1c0c appellent 00542f48 en
0x520 palette 0. Correction de la conclusion de [76](76-demarrage.md)
pour le français, confirmée par [257](257-menu.md). 004c0314 soustrait
5 à la langue, 004c031c teste la différence non signée supérieure à 10,
004c0644 combine ce résultat avec le masque 0x138. Pour 1 la branche
004c07e0 à 004c0804 écrit bien 1_006 au slot 0x2900.

005fc638 distingue l'animal du bâtiment. Pour ce dernier 00665f6c,
006660c8 et 00666220 donnent la planche et l'animation du modèle,
005fc6c8 charge +136 comme rang. 005fc950 réserve la suppression
du premier module aux animaux. 005fcb34 appelle 00543434 avec le
rectangle 1 pour le cadrage. 006044d4 charge MarketItemUnlockLevel,
00604ee4 le niveau +64. 00605f08–00605f68 utilise la fiche 99 pour
le centre vertical, largeur de 112 et police 0x520 palette 0.
