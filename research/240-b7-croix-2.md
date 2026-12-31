# 240 — B7 : la croix de fermeture de la boutique (b7-croix-2)

Suite de [157](157-b7-croix.md). Écart B7 : « la croix de fermeture de la
boutique n'est pas correcte au niveau UI ». Retour du propriétaire après
`b389a3a` : « je ne vois aucun changement pour la croix ».

## 1. Le défaut trouvé dans le code

`Market::draw` peignait la fiche 5 **deux fois** : une fois dans la boucle
`STATIC_ROWS` (position 3, donc **avant** le fond du panneau, fiche 83) et une
seconde fois **à la fin de `draw`**, par-dessus tout le contenu. Le dernier
appel gagne : la frame 12 de `28_000` (carré rouge 54×54, croix blanche) restait
donc visible en carré, exactement comme avant le correctif de `b389a3a` — d'où
le « aucun changement » du propriétaire. Le relais de `b7-croix` décrivait bien
le retour dans `STATIC_ROWS`, mais le dessin final n'avait pas été retiré.

## 2. Correctif

- Suppression du dessin final de la fiche 5 : la croix ne reste que dans
  `STATIC_ROWS`, avant la fiche 83 (fond du panneau). C'est l'ordre décrit par
  le propriétaire le 31 décembre (« la croix est sous l'interface de boutique
  qui fait voir une croix arrondie ») et conforme à `research/157` §7.
- La frame appuyée `+0x28 = 32` reste appliquée pendant l'appui (même couple
  12/32 que la croix de P13, research/117).
- Zone cliquable inchangée : `disc_hit` sur les bounds de la frame 12
  (54×54 → disque de rayon 27, centré sur la fiche), `Release::Close`.
- Commentaire de `close_hit` corrigé : il citait encore « frame 38 de `32_001` »
  (piste fiche 185 écartée), il décrit maintenant la frame 12 de `28_000`.

## 3. Test

`la_croix_reste_hors_du_panneau_et_au_dessus` vérifie en plus que la fiche 5
précède la fiche 83 dans `STATIC_ROWS` (donc qu'elle est peinte sous le fond).

## 4. Limites

- Capture du client : le job a été relancé deux fois ; la première capture est
  tombée sur le dialogue du tutoriel (Sid/Manny), la fenêtre suivante était
  hors écran puis fermée. La comparaison visuelle avec la capture de l'original
  du 30 décembre reste à faire par le propriétaire.
- Masque rond : le disque blanc de l'original viendrait de la découpe de la
  fiche 83 (fond du panneau) ; le candidat fiche 82 (`28_002`, frame 102,
  `FillRect` blanc 431×150, drapeau `0x40`) n'est toujours pas tranché →
  UNKNOWNS.

## 5. Deuxième retour du propriétaire : « ce n'est toujours pas bon »

Mesure de la référence (capture de l'original du 30 décembre, 1914×1048,
recadrée 400×260+1520+0) : le bouton de fermeture est un **disque blanc** avec,
dedans, un **disque rouge** portant une **croix blanche**. Aucun carré : la
frame 12 de `28_000` telle que le client la compose (FillRect rouge 54×54 +
deux Image) **ne peut pas** donner ce dessin, quel que soit l'ordre.

- `28_000.png` contient pourtant un **disque rouge à croix blanche** (bas du
  paquet) et un carré rouge à croix blanche (bas gauche) : les deux variantes
  existent dans l'atlas.
- `28_002.png` contient des **anneaux/disques blancs** et des pièces d'UI.
- La **fiche 82** (`19_019`, id 214, `x 918`, `y 54`, `28_002` frame 102,
  bounds 63×65) n'est **jamais dessinée** par le client : c'est le seul
  candidat au disque blanc, mais son unique module (`FillRect` blanc 431×150,
  drapeau `0x40`) ne s'interprète pas comme un disque sans décodage.
- Conclusion : le défaut n'est plus l'ordre de dessin mais **la composition du
  bouton** (disque blanc + disque rouge + croix). Interdit d'inventer : à
  trancher par décodage des frames 12 de `28_000` et 102 de `28_002` (modules
  et rects d'atlas), puis par comparaison pixel à pixel.

### Recette de capture (à réutiliser)

1. `bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &`
2. La prévisualisation ouvre d'abord le **dialogue du tutoriel** : il faut
   cliquer (flèche en bas à droite) jusqu'à « C'est parti ! » puis jusqu'à P19.
   `xdotool mousemove 1195 600 click 1` en boucle.
3. `fenetre-jeu.sh` maximise la fenêtre et elle passe **derrière** le terminal :
   `xdotool windowraise $(xdotool search --class miniquad-application | head -1)`
   puis `grim -g "3,29 1914x1048"`.
