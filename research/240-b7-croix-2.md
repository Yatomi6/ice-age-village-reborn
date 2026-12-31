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

## 6. Décodage des frames (dump du cache, hors dépôt)

`28_000` frame 12 (croix) : `FillRect 0xffff0000` 54×54 à (-27,-27) + `Image`
atlas (957,720) 49×25 à (-25,-22) + `Image` atlas (95,700) 31×27 à (-14,-12).

`28_002` frame 102 (**fiche 82**, id 214, `x 918`, `y 54`, parent 95, sheet 202,
frame 102, anim -1, visible) : **un seul module, `Image` d'atlas (79,288) 63×65**
à (-31,-32). Le drapeau `0x40` du fmodule n'est pas un drapeau de dessin :
c'est le bit 8 de l'index compact de module (`fmodule_index` → module 260), il
désigne bien cette image. Le crop 63×65 de l'atlas est un **anneau blanc percé
d'un trou circulaire transparent** (alpha 0 en (0,0) et au centre (31,32),
opaque sur l'anneau) : c'est le masque rond du bouton.

Recomposition hors client (magick, hors dépôt) : carré rouge 54×54 + les deux
images de la croix + l'anneau par-dessus = **bouton rond blanc à disque rouge
et croix blanche**, conforme à la référence du 30 décembre (disque rouge mesuré
83×102 px sur 1914×1048 ; anneau 63×65 ≈ 115 px de diamètre).

## 7. Ce qui est implémenté

- fiche 82 ajoutée à `STATIC_ROWS` (donc chargée : sheet 202 = `28_002`) ;
- `Market::draw` peint, par-dessus tout le panneau : fiche 5 (frame 12, ou 32
  pendant l'appui) **puis** fiche 82 (anneau blanc) ;
- `close_hit` prend les bounds de l'anneau (fiche 82, 63×65) : c'est le bouton
  réellement visible, qui déborde du coin du panneau.

## 8. Écart résiduel (UNKNOWN)

Les coins du carré rouge 54×54 dépassent de l'anneau (rayon 31,5 contre 38,2
pour un coin) : 4 petits triangles rouges restent visibles hors de l'anneau,
alors que la référence n'en montre aucun — l'original **découpe** donc le carré
au trou circulaire de l'anneau. Aucun module de la frame 12 ne porte cette
découpe (pas de module de masque, aucun `Clip` dans le dump) : mécanisme non
décodé.
