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
  Les flottants 50 et 0,4 de 00533ef0 sont des seuils. Ce chemin n'établit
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
champs loc_title et loc_intro fournissent le titre et le corps après clic
(avant sélection de la police). Le dialogue de niveau 2 vient de 004e7784 et reste indépendant.

006c9114 passe la sorte 3 (pile +10), +104 (pile +18), les deux clés de
confirmation (pile +70/+78) et le rappel 004e5064. 006f36cc copie les clés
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
