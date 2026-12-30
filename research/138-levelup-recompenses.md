# 138 — Panneau 0xb au niveau 2, premier village

Lecture du dump et des branches indirectes ARM64 (adresses Ghidra = ELF
+ 0x100000). Profil neuf du tutoriel, sans événement ni offre distante.

## Sélection

00526f88 remet +b08 à zéro puis cherche le niveau dans +af0 (21_018,
champ +84, recherche 28). Aucun palier à 2. 005e0850 appelle 006aea64
avec le niveau courant, types libres et argument 8 actif. Dans le cache
local, 21_002 donne trois offres au seuil exact +64 hexadécimal
(006afb3c et insertion par 00657568). Elles passent le plafond 006ae7b0
(indices 817 et 824), ont le monde 0, les bits 6 au masque +138, les
indicateurs flags_a nuls et aucun projet ou achat de ces modèles sur
ce parcours (006adb84, 006af2b8). Voir aussi recherche 104. Aucun
autre seuil ni filtre de profil distant n'est extrapolé.

006b0210 garde au plus 1, 1, 2 offres des types 0, 1, 2. 006b0450
(006b051c–568) compare les types dans cet ordre. Ici une de chaque,
dans +1d58 puis copies +1d40. Ordre castor, bain de boue, champignon.
005e0850 branche différence 0x18 et +b08 nul (005eaf58) active 27–31
sans demi-pas, 50 et 52. 27–28 prennent 0x207. 00553a9c et 00553c5c
choisissent 0x1f2 pour 29–31 (monde 0 seul). Niveau inférieur à 3,
donc +954 ne change ni ces frames ni les callbacks ici.

## Dessin

00563060, table relative 0165a418, même branche 3 et +b08 nul.

- 49 → 005adab0, +9ec ≤ 1, 24_000 frame 0x62. 51 → 005b3940,
  même paquet frame 0xd. 50 → 005b4644 et 52 → 005b25c0,
  format x%d (01660e6a), alignement 3. 00526f88 lit 21_000,
  reste non nul modulo indice 844, sous les seuils 1010 et 1008,
  donc indice 1007 pour +9ec. Pour +9f0, puissance avec indices
  845 et 846 puis 00530b04 à la dizaine pour le résultat sous 100.
  Le cache donne un gland puis soixante pièces. Affichage uniquement.
- 53 → 005b3790 puis 005c0d24, modèle 0, +12c et +12e plus deux.
  55 → 005bed58 puis 005c97c4 et 57 → 005bf7c0 puis 005cc258,
  modèles 1 et 2, 00665f6c et 00666220 en monde 0. 0078b9a0 prend
  la première frame de l'animation. 00543434 centre sur le rectangle
  1 des modèles ou le 0 des monnaies (taille des bounds pour celles-ci),
  avec demi-tailles entières et échelle limitée à 1.
- 61 → 005ac3a4, liste non vide, MessageLevelUpUnlock, 00543028
  alignement 3. La fiche 14 ne porte pas ce texte (0165a3b4).
- 25 → 005871cc puis 0059cb78 et 0059cbdc, MessageLevel_Number,
  deux passes à +2 et −1, échelle 1,6. Le centre de la fiche reste
  hors champ. Aucun déplacement vers le titre trouvé.

## Ancrage

Correction de 129. 0055332c lit 0165b7a0 (mots 27 et 11 pour les
types 1 et 7), 00553678 cherche l'identifiant dans word[1]. Les enfants
du fond 24 prennent son delta 005536bc, puis 00553938 recopie les
positions. À échelle logique 1, x du fond = largeur / 2. Le titre
recentré ensuite par 005eff4c ne doit pas recevoir deux fois ce delta.
