# Niveau 2 · guidage après P8
006cd734, tâche 10 de Breeding1 → 004e6018 → fermeture 004bcc38(8,0) puis 004e5130.
004e5130 teste DAT_019b2630 nul et parcourt la liste +0x1de8 par +0x100.
0073b5fc identifie ani_sloth, état +0xec = 4 → 004e53ec, appel virtuel +0x10 sur UI+0x3b8 avec 6.
Autre accès par 00675044 et slots de nurserie. Aucune coordonnée directement dans 004e6018.

005e0850 cas 8, fiche 1 → 004e5f9c, appel 004e5fac → 004e6018 comme GO.
006f8930 cas 6 → 006fa398 et 006f68a8. Les méthodes virtuelles manquent au dump.
Lecture ARM64 de libiceage.so fournie (adresse ELF + 0x100000), dont le rappel de croix.
006faaf8–006fab0c → 00869888 sur cible +0x68, X +0x240 et Y +0x244 corrigé, puis 006f6d24 direction 1.

Profil neuf, nid libre (22, 00675044). Vtable 01932dd0, +10 → 006fa474 filtre ani_sloth, 0073dae4 faux.
006fa524 écrit la cible. +ec différent de 4 conserve l’état initial 0 (006fa3f0), 4 saute à 8 (006fa6d0).
+28 → 006fa7c4, état 0 → 1, table 016731e0 → 006faa3c. 006faab4 lit 0078b968, rang 4.
Centre = pivot monde moins en Y la hauteur mise à l’échelle × UI+11e50 (profil 0,5 de 79/91), seuil nul, sans FOCUS_LIFT.
