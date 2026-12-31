# 249 — Composition du haut de P0

Contrôle du 31 décembre, capture privée Waydroid 1455 × 110 comparée au
test à 1455 × 1048. Sources locales 19_000, méta et texture de 24_004,
dump all.txt.

- 0055e500 distingue les types 1 et 7. Les mots 5/6 de 7 et 12 sont
  planche et frame. Les traiter comme une taille centre le titre en (9,134)
  et le coupe à gauche, visible dans la capture avant correction.
  004c92c4 arme les textes 9, 10 et 16 (+0x48, +0x50, +0x80).
  Le dump échoue sur 0055e820. Vérification ARM64 du binaire local
  (adresses Ghidra = ELF + 0x100000). Table 01659640, P0 → 005614fc,
  puis 0165a888 indexée par numéro de fiche moins deux. La fiche 9
  (0059abb8) pilote le découpage XP. La fiche 10 (0059a844 → 005a9cb0)
  lit le nom à +0x1f0, puis MessageHUD_Name si vide. 005bde60 appelle
  00542f48 avec le centre, la largeur de la fiche, police 0x51b et
  alignement 3. 00792cf8 réduit le texte à la largeur disponible (170).
  La fiche 16 (0059a87c) repeint l'étoile 12 puis 005c450c utilise le
  centre et la police 0x51b sans cette réduction (langues du test).
- 004c92c4 appelle 004e6914. Sa branche +0xc et +0x2b actifs rend visible
  68 (+0x220), désactive 70 à 73 et 67. C'est l'aspect de référence,
  sans VIP. 473 couvre x 241 à 485, y 0 à 57, reliant 269 (fin 241)
  et 3 (début 464). Les deux dernières lignes du module au centre sont
  noires d'alpha 47 et 22. Aucune ombre supplémentaire à créer.
  Les plages horaires commandent 1 et 3, pas 68. 005e0850 masque 13,
  14 et 15 à l'initialisation de P0 (all.txt 309949).
- 004c92c4 active 0x5f (95), 93 et 94. 95 est l'anneau blanc de 102
  unités, image 187 devant l'avatar. 464 est un FillRect de 66 unités
  et non une image à agrandir. La position de l'anneau est celle de
  la fiche 95. 005536bc ne justifie aucun étirement du fond sur écran large.
- Correction U059. 004c135c recopie le panneau avant et après 0055332c.
  Dans ce dernier, 0165b7a0 contient 27 et 11 pour les types 1 et 7.
  00553430 charge ce mot en argument de 00553678 (recherche par identifiant).
  L'identifiant 103 désigne la fiche 95, mot 26 = 1. 005536bc applique
  donc à tous les enfants le delta entier de 95, soit
  floor(467 × largeur logique / 960) − 467. Les images gardent leur
  taille. 00743f98 donne la largeur logique à partir de la fenêtre
  entière. Une bande découpée de 1455 × 110 ne donne pas cette largeur.
