# 157 — B7 : la croix de fermeture de la boutique (P19)

Écart B7 du [tableau des écarts](../docs/progress/ecarts-tutoriel.md) : « la
croix de fermeture de la boutique n'est pas correcte au niveau UI ». Valeurs
lues dans la table `19_019` du cache privé (`/var/tmp/reborn-p55.qVWSpREh`),
comparées à la croix de P6 ([117](117-p6-croix.md)).

## 1. La croix est la fiche 5 de `19_019` (id 12)

`19_019` : fiche 5, `id 12`, `x 919`, `y 52`, parent 95, mot +0x0a = `200`
soit `28_000` (`0066637c`), frame `12`, animation `-1` (frame fixe), +0x14 = 1
(visible) et mot 20 = `32`, la frame appuyée. Deux faits la désignent : son
**id 12** est celui de la croix de P6 (fiche 0 de `19_006`, research/117), et
sa position (`x 919`, `y 52`) est le coin haut-droit du panneau.

La frame 12 de `28_000` mesure 54×54 (bounds `(-27, -27, 54, 54)`) : un
`FillRect` rouge opaque `0xffff0000` de 54×54 et deux `Image` (49×25 et 31×27),
même structure que la croix de P6 (rectangle rouge + image du X).

## 2. Le défaut : l'ordre de dessin

La fiche 5 figurait déjà dans `STATIC_ROWS`, en **deuxième position**
(`2, 4, 5, 32, …`) : elle était donc peinte avant la fiche 83, le cadre et le
fond du panneau, qui la recouvraient. C'est le défaut signalé par le
propriétaire. Correctif : la fiche 5 quitte la liste statique et `draw` la peint
**en dernier**, après le titre, les soldes, le compteur et les cartes, avec sa
frame appuyée 32 pendant l'appui.

## 3. Zone cliquable

`00552bd4` n'est pas découpée par le dump. La zone retenue est le **disque
inscrit** dans les bounds de la frame 12 (`disc_hit`), à la position de la fiche
5, donc pas le rectangle entier. Le clic rend `market::Release::Close` ; le
changement d'étape (`Stage::Market` → village) appartient à `hud.rs`, fichier
interdit à ce lot : `_ => return false` y absorbe encore `Close`.

## 4. Pistes écartées, avec leurs mesures

- Fiche 185 (id 201, `x 715`, `y 24`, planche 401 = `32_001`) : la famille
  `32_0xx` est **vide** dans le cache (en-tête de 75 octets, zéro frame).
  `Sprite::load` échouait, `Market::load` rendait `None` et le client tombait
  sur la coquille de diagnostic (« écran P55 indisponible »).
- Fiche 184 (id 179, `x 758`, `y 28`, planche 4 = `24_004`, frame 157) : ses
  bounds sont 136×57, une bande horizontale, pas une croix. Peinte en dernier,
  elle cassait visiblement l'interface.

## 5. Tests

`la_zone_de_la_croix_suit_le_disque` et
`la_croix_reste_hors_du_panneau_et_au_dessus` (fiche 5, planche 200, frame 12,
hors de `STATIC_ROWS`) : `cargo test --locked -p reborn-app market` → 4 passés.
Le client démarre et va jusqu'à P19 (« Contrôle P19 depuis [4, 7] vers (4,7),
sans achat »). La confirmation visuelle de la croix reste l'essai du
propriétaire : la boutique n'est atteinte qu'après plusieurs écrans du tutoriel.

## 6. Ce que peint vraiment la frame 12, et ce qui manque

La frame 12 de `28_000` recomposée (hors dépôt) est un **carré rouge 54×54**
(`FillRect` `0xffff0000`) portant une **croix blanche** (deux `Image` 49×25 et
31×27). Les coins du carré sont donc visibles : c'est l'aspect « brut »
signalé par le propriétaire, qui attend un bouton rond parce que cette croix
doit être **sous** une autre interface.

Deux candidats au masque, tous deux à la même place :

| Fiche de `19_019` | Position | Image | État |
|---|---|---|---|
| 5 (id 12) | `x 919`, `y 52` | `28_000` frame 12 (54×54) | dessinée, avant le fond |
| 82 (id 214) | `x 918`, `y 54` | `28_002` frame 102 (63×65) | **non dessinée** |

La fiche 82 porte un seul module : `FillRect` blanc `0xffffffff` de
431×150, drapeau de module `0x40`, pour des bounds de 63×65. Les dimensions ne
correspondent pas aux bounds et le client ne traite pas le drapeau `0x40`
(`intro.rs`, `Module::FillRect` peint un rectangle plein) : impossible de
conclure sans le rendu d'origine. Points à trancher avec le propriétaire :
la croix est-elle masquée par un **anneau blanc** (même place, trou au centre)
ou par le **coin arrondi du panneau** ? La réponse fixe la fiche et le drapeau
à implémenter.

## 7. Confirmation du propriétaire (essai du 31 décembre)

« il y a bien la croix carrée rouge, mais elle est sous l'interface de boutique
qui fait voir une croix arrondie. » L'ordre est donc celui d'origine : la fiche
5 est peinte **avant** le fond du panneau (fiche 83), dont la découpe rend la
croix ronde. Le défaut de B7 venait bien de mon premier correctif, qui la
peignait par-dessus : la croix est remise dans `STATIC_ROWS`, à sa place, et
seule la frame appuyée `+0x28 = 32` est ajoutée pendant l'appui (même couple
12/32 que le bouton de fermeture de P13, research/71).
