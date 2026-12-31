# 254 — Reprise d’un objet posé et H3

Sources privées du propriétaire, dump Ghidra et ARM64 de même empreinte que
[97](97-pose-habitat.md). Les branches 004ac…–004b0… manquent au dump.
Lecture par llvm-objdump avec base 0x100000.

## Prise

- 004ae0d8 conserve la sélection en UI+710 et lit le type modèle +30.
  Le type 0 va vers P6 (004b0a34), les types 1 et 2 vers la branche
  004af65c, P7 en 004af7e4 hors variante P86 (+f8 et 007d0e94).
  Le type 3 a sa propre branche (004af44c). 005e0850 lie 004ddc94
  aux fiches P6/7 et P7/5 (offsets 38 et 28), aussi P47/17.
  0049e844 ferme par la fiche 0. Le bouton 3 de P6 sert à une autre action.
- 004ddc94 vérifie 006f7e3c, ferme la fiche, appelle 006f0a28 sur UI+4e0
  et 0073cff8. Le couple (2,2) désactive l’option 1 (rotation).
  Autre chemin en 004ad000–004ad120, sélection déjà faite, écarts par
  axe ≤ 34 et w21 requis. Il exclut (99,0). Ce seuil est spatial,
  aucune durée d’appui long n’en découle.
- 006f0a28 garde l’original à +98, crée la copie +a0 à la même case
  et cache l’original (+280). 0073cff8 enlève son masque via 0065cf68.

## Pointage et validation

004afff0/8 actualise les commandes des deux modes. En plus de la proposition
initiale au centre décrite en [242](242-h3-habitat-deplacement.md),
004ad228 et 004ad328 lisent le toucher, 00497444 soustrait le demi-écran,
divise par le zoom, ajoute le centre et tronque avant 0065bf68/9c.
004ad25c et 004ad364 appellent 004da8c4 puis 00532094 (correction aux
bords de la vue), 0073c23c et réinsertion. Au relâchement court par axe
(004ad414 et 004ad540), 004ad490 et 004ad5b8 passent directement de
004da8c4 à 0073c23c. Pas de test de case imposée ici. 006e4084 applique
un panoramique aux bords. 0052ef18 gère notamment le multitouch.
Le suivi du centre pendant le panoramique est demandé pour H3, la fréquence
de rappel de 004d5a1c n’est pas établie.

Grille et empreinte selon [97](97-pose-habitat.md) et [113](113-v1-collision.md).
0073b570 ajoute 0x10 en mode strict si le masque porte 4. La grille
0065d178 ajoute 0x606, donc une route 0x802 ou l’eau de masque 2
bloque un habitat. Le masque 0x801 des marcheurs ne définit pas la pose.

004dc9ac teste le slot +b8 de la copie. Si accepté, 004dca14 appelle
006f1e9c qui transfère la case +e0, l’orientation et selon le type le
bonus +27c, réoccupe par 0073bdf4 et retrie par 0073b768. 006f14c8
restaure l’occupation et la visibilité de l’original et retire la copie,
donc sans transfert en cas d’annulation. 004dca2c appelle 004c9264.
Le client de démarrage relit start.data et seul le nom est persisté
par loading/profile.rs. L’identité de ces objets dans IceAgeMap reste ouverte.

## Textes et contrôles

La table relative 01659640, indice 7, mène à 005627dc (UI+710).
00565854 indexe 0165a560 par fiche moins sept. La fiche 7 prend la clé
du modèle +18 (0056587c), localisée par 0057a99c et centrée par 0057aa08
(police 0x520, alignement 3 comme P6/10). Les fiches 12 et 13
(0056f2a0 et 0056ec20) emploient 016607cf et 016607e8, les mêmes clés
que [P6/17 et 18](88-p6.md). 005e0850 cas 7 impose le fond 73 sur
le profil standard. 005f28ec prépare aussi un texte de bonus pour le
type 2. Le filtre tactile +2a8 de 0073c548 dépend des états objet +2b4
et +2a0 (0073d204, 0073d254). Aucun champ unique de permission identifié.

004aa22c–004aa498 définit les trois séries de frames de UI+4e0, dont
398 pour la rotation neutralisée et 323 pour la croix pressée.

006f0d04 ramène à zéro un y négatif à partir de −1000 inclus et
strictement supérieur à moins deux fois la hauteur maximale des boutons
au repos (006f13d4). Le cas concerne surtout les grands arbres.
