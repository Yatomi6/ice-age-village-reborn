# 117 — P6 : croix de fermeture (fiche 0) et couleur des textes 15/16

Suite de [98](98-compagnon-p6.md). Deux points du retour du propriétaire
(essai du 30 décembre) : la croix de fermeture « ne rentre pas bien dans
l'interface », et les textes du rendement et du temps restant manquent de
contraste. Aucune capture : toutes les valeurs viennent de l'APK et de la table
`19_006` du cache privé (`/var/tmp/reborn-p55.qVWSpREh`). Adresses Ghidra
(base d'image `0x100000`) ; les adresses image sont données en complément
quand la fonction n'est pas découpée par le projet d'analyse.

## 1. La croix est la fiche 0 de `19_006`

`19_006.bin` (23 fiches, parent 96) : la **fiche 0** porte `id 12`, `x 627`,
`y 321`, sprite `+0x0a = 200`, frame `+0x0c = 49`, animation `-1` (frame fixe),
`+0x12 = 1` (bouton) et `+0x14 = 1` (visible). Le sprite 200 est `28_000`
(`0066637c` : 200–299 → chemin `/28`, indice `200 % 100 = 0`).

La frame 49 de `28_000` (bounds `(-18, -18, 36, 36)`) est composée de deux
modules :

| Module | Contenu | Position |
|---|---|---|
| 100 | `FillRect` opaque `0xffdc0000` (rouge), 36×36 | `(-18, -18)` |
| 99 | `Image` 19×17 (le X) | `(-9, -8)` |

C'est donc un carré rouge de 36×36 avec la croix claire au centre, dessiné à
l'origine de la fiche, soit la boîte `609..645 × 303..339`.

Les autres fiches de contrôles sont `3` (id 10, frame 48, 314×87, bouton
« déplacer »), `4` et `7` (frame 47, 158×88) et `2` (id 99, frame 57, variante
appuyée du bouton 3, visible elle aussi, non dessinée par le client).

## 2. Échelle : 1,0 pour la croix, 1,33 pour le fond

`0054313c` (dessin d'une fiche type 1) appelle
`006e17c8(UI, sprite)` → `006e1844(manager, chemin, sprite)`, qui applique le
**facteur de feuille** (`00795324`) selon le chemin et l'indice :

| Chemin (`0066637c`) | Indice | Facteur |
|---|---|---|
| `/30` (`0165cea8`) | 2, 5, 6 (< 7, masque `100`) | 1,33 |
| `/36` (`0165ceb4`) | 1, 4, 6 | 1,33 |
| `/28` (`0165c6cd`) | **2 seulement** | 1,33 |

`202` (fond du panneau, `28_002`) tombe dans la dernière branche → **1,33**
(c'est le `HD` déjà utilisé par le client). `200` (contrôles et croix,
`28_000`) n'est dans aucune branche → **1,0**. Le client dessine donc déjà la
croix à la bonne échelle : pas de facteur oublié ici, contrairement au 2,0 des
marcheurs ([107](107-v1-taille.md)).

`0054313c` n'applique par ailleurs que les drapeaux `+0x38` (bits 0 et 1 :
`UI+0x824`/`UI+0x828` sur `DAT_019860d0`) ; les fiches de `19_006` ont
`+0x38 = 0`, donc aucun facteur d'écran.

Vérification géométrique : le fond du panneau (frame 71 de `28_002`, bounds
`(-137, -120, 273, 259)`) pose à l'échelle 1,33 un panneau de
`297..661 × 285..602` autour de `(480, 445)`. Son coin haut-droit comporte une
**découpe transparente** de 25×24 unités locales, soit `609..641 × 304..336` en
coordonnées de fiche — exactement la place du carré rouge `609..645 × 303..339`
(3 px de recouvrement sur le bord). La croix est donc conçue pour être **sous**
le fond, qui la masque au niveau de son bord.

## 3. Ordre de dessin : la croix passe avant le fond

`0055e500` (boucle de dessin d'un panneau) parcourt les fiches par **indice
croissant** (`uVar10 = 0 … count-1`) et appelle `0054313c` pour les fiches
type 1 visibles, `0055e820` pour les type 7. La croix est la fiche 0 : elle est
donc dessinée **avant** le fond (fiche 1), puis viennent 2, 3, 4, 7 et les
textes 10 à 18.

Le client dessinait `[3, 4, 7, 0]` après le fond : la croix passait donc
par-dessus le bord du panneau, d'où le « ne rentre pas bien ». Correctif :
ordre `[0, 1, 3, 4, 7]` (constante `FICHE_ORDER`). Le fond masque désormais le
débordement de 3 px, comme dans l'original.

## 4. Zone cliquable

La fiche 0 est un bouton (`+0x12 = 1`) sans zone tactile explicite
(`+0x1a = +0x1c = 0`) : la zone est le rectangle de sa frame, ici le `FillRect`
36×36 en `(-18, -18)`, soit la boîte `609..645 × 303..339`, identique au dessin.
Le client ne testait que la fiche 3 (bouton « déplacer ») : `hit()` couvre
maintenant les fiches 3 et 0 (`BUTTON_FICHES`), via `fiche_hit` (rectangle de la
frame autour de l'origine de la fiche, même règle que `0054313c`). Aucune action
n'est associée au clic : le gestionnaire de la croix dans le binaire n'est pas
établi (entrée `UNKNOWNS` proposée).

## 5. Couleur des textes 15 et 16 (et du « Prêt »)

`00542f48(UI, police, couleur, texte, x, y, alignement, alpha)` :

1. `0078e550(0, 0, 0, police)` puis `00792cf8(…, x+1, y+1, …, alpha/3)` :
   l'ombre, en noir, à un tiers de l'alpha ;
2. `0053f910(UI, police, couleur)` : la couleur de palette ;
3. `00792cf8(…, x, y, …, alpha)` : le texte.

`005733e4` (fiche 15) charge `csel w2, 10, 1` selon `UI+0x11fe8` : la palette
vaut **1** sur le profil standard (image `0x47340c`, `bl 0x51a748`). La fiche 16
saute dans le gabarit partagé `0059f608` (image `0x49f608`), qui branche vers
`005ae918` puis dessine par `00542f48(UI, 0x51f, palette, …)` avec le même
`csel w2, 10, 1` (image `0x4ae9dc`). Le « Prêt » (`MessageReady`) réutilise le
même appel avec le même `param_3`.

`0053f910` cas 1 : `r = 0x3e088889`, `g = 0x3f169697`, `b = 0x3f49c9ca`, soit
**(34, 150, 201)**. Le client peignait ces trois textes en blanc
(`tint [1; 3]`) alors que le bandeau bas du panneau, où tombent les fiches 15 et
16, est **blanc opaque** (échantillonnage de la frame 71 de `28_002` aux
coordonnées `475..625 × 582..608` et `317..467 × 582..608`) : d'où l'absence de
contraste. Le titre (fiche 10) est sur le bandeau bleu (`39, 171, 253`) et reste
blanc : `00542f48` y est appelé avec la palette 0 (`mov w2, wzr`, image
`0x4a1858`), ce que le client dessine déjà.

Correctif : `LABEL_TINT = [34/255, 150/255, 201/255]` passé aux textes des
fiches 15, 16 et au « Prêt » (`icon_text`, `text_layer_tinted`). Les libellés
17/18 et le titre gardent leur couleur actuelle : leurs appels `00542f48` n'ont
pas été relevés dans ce lot.

## 6. Police : identifiant 0x51f, fichier non établi

Les fiches 15 et 16 utilisent la police `0x51f` (`00542f48`), le titre `0x520`
et les libellés du HUD `0x51b`. La correspondance identifiant → fichier du cache
(`1_000`, `1_005`…) reste non établie : `UI+0x1cf8` est un tableau de pointeurs
rempli hors du dump ([66](66-panneau-ui.md) §12.7, [09](09-fonts.md)). Aucun
changement de police n'est fait : le client garde `1_005` (`hud.labels`) pour
ces textes, la couleur réglant le contraste. Entrée `UNKNOWNS` proposée.

## 7. Tests

- `fiches_are_drawn_in_ascending_index_order` : `FICHE_ORDER` croissant, croix
  (0) avant le fond (1).
- `cross_hit_zone_matches_the_drawn_square` : `fiche_hit` sur la géométrie réelle
  de la fiche 0 (`(627, 321)`, bounds `(-18, -18, 36, 36)`) → `609..645 ×
  303..339`, et sur la fiche 3 (`(317, 396)`, 314×87).
- `yield_and_timer_use_palette_index_one` : `LABEL_TINT = (34, 150, 201)/255`
  (`0053f910` cas 1) et `BUTTON_FICHES = [3, 0]`.

## 8. Limites

- Le clic sur la croix n'a pas d'effet : la commande associée dans le binaire
  (retour à l'état Animal / fermeture du panneau `19_006`) n'est pas décodée, et
  le gestionnaire d'étapes vit dans `loading/hud.rs`, hors de ce lot.
- La fiche 2 (id 99, frame 57, variante appuyée du bouton 3) et la fiche 19
  (id 104, image 86×104 en `(263, 430)`, visible) restent non dessinées : elles
  sont visibles dans la table et passées par la boucle de `0055e500`. Hors des
  deux points de ce lot ; à traiter séparément.
- Aucune vérification visuelle : le propriétaire juge l'écran.
