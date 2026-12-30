# 148 — File du niveau 2, offre et introduction de quête

Relecture de [144](144-suite-bulle-sid.md) avec le dump et la bibliothèque
ARM64 locale. Adresses Ghidra = ELF + 0x100000. Pour les appels absents
du dump, contrôle des branches BL/B, tables de saut et relocations de la
bibliothèque locale. Profil village neuf sans panneau concurrent.

## Caméra

- Dans la bibliothèque, les références directes à 008697e0 sont 0050c79c,
  0050ce44, 00533ef0, 00701084, 00701110, 0070a4ec, 0080fb24, 00861084,
  0086497c et 00864a04. Les deux premières appartiennent à 0050bf6c, la
  troisième à 00533d54. Aucune de ces dix instructions dans 00499958.
  Les appels 0050c79c et
  0050ce44 de navigation transmettent x, y − hauteur/4/zoom courant,
  zoom courant (UI+8c8), 50, 0,4 et la caméra 019ac2e8. Comme en
  00533ef0, 50 et 0,4 sont des seuils (00869888 et 00869948). Ce chemin n'établit
  aucun événement de la quête.
- 004d1858 appelle 006c57b8 avant 004e7784. 006c9af0 pose +52 à 1,
  006ca48c peut le retirer si la tâche manque. 0071eae8 arme la bulle,
  006cc798 réactive le porteur inactif par 006cd254 puis 0071ed54 et
  0071ed8c réinitialisent la direction. La disponibilité précède le dialogue.
- 004e7784, niveau 2, place l'acteur 0 en (8,7), oriente les acteurs 0 et
  1, **enfile** 006f3dfc(1) en 004e7864 avant 006f3c24(1000), puis les sept
  dialogues de [99](99-suite-niveau2.md) si UI+b34 nul. La sortie commune
  en 004e85f8 enfile **006f3dfc(0)** (appel 004e8604), y compris si saut.
  006f3dfc construit 006f60d4, numéro en +20, file 006f39f4. 006f3fdc
  active le slot +10 (01932ba0+10 → 006f611c), qui démarre 00499958.
  006f611c marque +8, distinct de +10 écrit par 006f3618. 00499a7c
  termine l'action sur UI+b28=1 et DAT_019ac330 nul. Chaque action
  s'exécute une fois. Le clic de quête est indépendant de cette file.
- 00499a00–00499a60, acteur +340 égal au numéro demandé, directions 2 puis
  0 par 0071ed54, durée par 0071b7fc, ensuite 008699d4 copie immédiatement
  les deux coordonnées de l'ancre (x, y − (DAT_0198695c >> 2) / zoom courant).
  Pas de zoom demandé. Aucun arrêt répété lié à +2a6. La garde de marche
  0071ee64 est +310 et la reprise à 0xfa1 ms dépend du pointeur 01984190.
  La méthode stop du module réservé walkers.rs ne couvre que la direction
  finale et la remise à zéro de l'horloge.

## Après le clic

0071f160, +344 valide et +2a7 nul, appelle 006c89b0(...,1,0) puis ferme
P9 et actualise l'acteur. Pour +52 non nul, 006c89b0 passe **deux** chaînes
à 006f36cc. La définition +90 est localisée par 0072ea74 puis transformée
par 0072f248, +78 est localisé séparément. 006f4858 place la première en
+60, la seconde en +b8. 006f4ae8 copie +60 dans UI+b10 et +b8 dans UI+3a8
via 0049742c. L'offre du niveau 2 du cache de test est Breeding1. Ses
champs loc_title et loc_intro (Quest_Intro_Breeding1) fournissent le titre et le corps après clic
(avant sélection de la police). Le dialogue de niveau 2 vient de 004e7784 et reste indépendant.

006c9114 passe la sorte 3 (pile +10), +104 (pile +18), les deux clés de
confirmation MessageCashConfirmYes et MessageCashConfirmCancel (pile +70/+78) et le rappel 004e5064. 006f36cc copie les clés
dans le gestionnaire. 006f4ae8, +80 égal à 3 et P9 absent, ouvre **24**.
005e0850 cas 24 (005e18ec, table 0165acb4) choisit la frame 0 par
0165b5b0[acteur 0] et lie la seule fiche 3 à 004dbf04. 19_024, fiches
0,1,3 de type 1, 2 et 4 de type 7, dessin 0055e500. 00561a64 (table
01659640, cas 24) envoie 2 vers 0056c810 (titre UI+b10, police 51d pour
la branche courte, corps UI+3a8 en 51a par 0058997c, intervalle 32,
alignements 17 et 1), 4 vers 005670d4 (clé à 016607ad, police 51c,
variante 0, alignement 3, ombre 005e0050). Les commandes de confirmation
du panneau 3 ne sont pas câblées sur P24.

004dbf04 → 0049c398 → 004cc024 et 006f4244, slot +18 de 01932ae0
(006f56ac, relocation ELF 01832af8) → rappel +30, 004e5064. Le rappel
retrouve le rang UI+11f2c, appelle 006c5e90 puis 006c89b0(...,0,1) à
004e5100. Le premier passage a effacé +52. La branche nulle ouvre P8.

## P8 et commandes

- 006c89b0, +52 nul, ouvre 00497640(UI,8,1,1). Avec deux tâches,
  activation du fond 6 de 19_008 et extinction des variantes 4 et 8.
  005e0850 cas 8 installe le rappel 004e5f9c de la fiche 1
  (fermeture 004e6018). Pour les deux panneaux, 0055e1c8 initialise les
  boutons T1 par 006642c0 avec marges 5 >> 1. Sans rectangle interne,
  alignement 3 sur la taille de frame. Sinon 0078baac, rectangle 0,
  alignement 0x14. 00663d7c teste les bornes. Le T7 suivant n'est pas
  la zone du bouton.
- 00561d64, cas 8 de la table 01659640, fiche 10 vers 00569cb4 puis
  006ce050 (+90, police 51d si largeur suffisante et au plus deux lignes,
  variante 0, alignement 3). Fiche 11 vers 00569a10 et appel 00569a54
  de 006ce6b0 avec le coin de 11 et le pas y12 − y11. Chaque tâche non
  vide passe par 006ce860. La fiche 13 est un modèle inactif dessiné
  explicitement par 005433e8. Les autres coordonnées sont relatives à
  son pivot, décalé de la demi-taille de frame depuis le coin de ligne.
- Profil neuf, tâches 10 et 11, sous-type 2. 006c9af0 initialise les
  compteurs. 006ce860 compare le compteur à +7c. En dessous, +80 nul
  et UI+12010 nul, zone 17, pas d'achat pour sauter la tâche. Icône
  de +78 (+8a différent de 3), /34 entrée 1, 0078b9a0 puis ajustement
  00543434 au rectangle 18. Compteur (format 01673286, local_170) puis texte localisé (local_110)
  en 51a si le libellé tient sur une ligne, espacement 9, alignement 17,
  variante 1 pour UI+11fe8 nul. 006cddc0 exclut explicitement la tâche
  11 de cette espèce. Pour 10, il faut retrouver l'animal par 0050d0e4
  avant de dessiner 19 et 20 (Quest_GoToBTN, 51b). Cette résolution
  et la navigation associée restent à établir côté client.

## Prérequis de la reproduction

La base 40139c0 inclut dans P11 la frame de repos 5 de 24_001 des
animations 2 à 6 (00553e64). Sans aire ni module, elle ne produit aucun
dessin. Son rejet dans Sprite::load empêche néanmoins de charger P11
et bloque 004d1858. Constat reproduit avec le cache indiqué. Le correctif
1b1c5da déjà présent sur main filtre cette frame en amont. Pour permettre
l'essai isolé, le chargeur d'intro accepte ce seul cas vide vérifié,
sans créer d'image ni de zone et sans modifier le module P11.
