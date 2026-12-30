# 136 — H1 : le départ de la pose est le cadrage du panneau

Écart **H1** (habitat du paresseux proposé au mauvais endroit). Reprise à zéro
après deux valeurs refusées par le propriétaire : `(8, 3)` par l'ancre
`(-56, 147)` ([97](97-pose-habitat.md)) et `(10, 3)` par le centre caméra
supposé resté sur l'initialiseur statique ([127](127-h1-emplacement.md)).

Sources : `libiceage.so` ARM64 privé, adresses Ghidra, dump des 20 233
fonctions (`tools/cases.py`). Aucune valeur de capture.

## 1. Le point faux des deux tentatives : le centre caméra bouge

`00497504` lit le centre caméra `DAT_019ac348`/`DAT_019ac34c` et non l'ancre
`DAT_019ac2e8` (déjà établi). Le lot 127 en a conclu que ce centre restait la
valeur de l'initialiseur statique `0086974c` — la projection de la case
`(49, 49)`. **C'est faux** : `00552ddc` l'écrase à chaque ouverture de panneau
de la famille boutique.

`FUN_00552ddc(UI, 1)` (`0x552ddc`, branche `param_2 & 1`) :

| Ordre | Effet |
|---|---|
| 1 | `UI+0x11fe0 += 1` (compteur de la famille) |
| 2 | `008699d4(&DAT_019ac348, ancre)` : **le centre caméra reçoit l'ancre courante** |
| 3 | si `UI+0x1e28 == 0`, mémorise l'ancre en `UI+0x1e28` (i32 tronqués) |
| 4 | `UI+0x11e6c = DAT_019ac320` (zoom mémorisé), puis `DAT_019ac320 = 0.7` |
| 5 | `008699d4(&DAT_019ac2e8, cadrage) ` : l'ancre part sur le cadrage du panneau |
| 6 | `UI+0x1204f = 1` |

Étape 5, profil standard (`DAT_019ac2d8 + 0x11fe8` nul) :
`DAT_019acfa4 = DAT_019860d0 * -159.0` et `DAT_019acfb0 = DAT_019860d0 * -370.0`,
avec `DAT_019860d0 = 1.0` (recherche 80 : profil ≥ 321 px). L'ancre devient
donc `(-159, -370)`. La branche dino (`+0x11fe8` non nul) prend
`(611.7, -365)` et un zoom `1.7`.

La branche fermeture (`param_2 & 1 == 0`, `0x552e4c`) décrémente le compteur et
**ne restaure l'ancre que lorsque celui-ci retombe à zéro** :
`if (iVar3 + -1 != 0 && 0 < iVar3) return;`.

## 2. L'ordre réel des panneaux du tutoriel

- `005e0850` cas `0x13` (boutique `offline_store`, ouverte par `00494228`
  depuis la fiche 87) : `FUN_00552ddc(param_1, 1)` est la **première**
  instruction du cas (ligne 2401 de `005e0850`). Compteur 0 → 1, ancre
  `(-159, -370)`.
- `004945ec` (appui sur l'offre `ani_sloth` de la boutique) appelle
  `FUN_00497640(param_1, 0x0d, 0, 1)` : panneau de l'habitat. Ses appels ne
  contiennent **aucun** `004bcc38` : le panneau `0x13` reste ouvert.
- `00497640` n'ouvre un panneau que si son drapeau `UI+0x17a0 + id` est nul
  (`if (*pcVar1 == '\0') { 0055328c; 005e0850; *pcVar1 = 1; }`) et ne referme
  jamais un autre panneau.
- `005e0850` cas `0xd` (habitat) : `FUN_00552ddc(param_1, 1)` en première
  instruction (ligne 2158). Compteur 1 → 2, et **le centre caméra reçoit
  l'ancre du moment, soit `(-159, -370)`**.

Le même enchaînement vaut pour toute la famille (`0x0d`/`0x13`/`0x15`/`0x1d`,
recherches 64 et 71) : dès qu'un panneau de la famille a été ouvert avant
l'habitat, le départ de la pose est `(-159, -370)`. Seul un panneau `0x0d`
ouvrant la famille donnerait l'ancre du village ; le tutoriel passe par la
boutique (fiche 3 de P19, recherche 80), donc ce n'est pas le cas.

La confirmation `00498d84` referme `0xd` par `004bcc38(UI, 0xd, 0)` →
`00552ddc(UI, 0)` : compteur 2 → 1, retour immédiat, centre caméra inchangé.
Aperçu et pose confirmée partent donc du même point.

## 3. Ce que le départ devient

`004d5a1c` (`LAB_004d68c0`) pose le pixel du centre de l'écran
(`DAT_01986960 >> 1`, `DAT_0198695c >> 1`), donc le terme en pixels de
`00497504` est nul :

```
x = (int)(-159) = -159      y = (int)(-370) = -370
```

`0065bf68`/`0065bf9c` (`DAT_01986848 = 48`, `DAT_0198684c = 24`) :

```
cell_x = (int)(-159/48 + -370/24) = (int)-18.729 = -18
cell_y = (int)(-370/24 - -159/48) = (int)-12.104 = -12
```

`004da8c4` borne alors chaque coordonnée dans `[0, dimension - empreinte]`
(`if (iVar3 < 0) *param_2 = 0;`) : le départ est **`(0, 0)`**.

## 4. Rejeu sur la grille complète de `start.data`

Grille 98 × 98 à `0x401` ; parcelles `(0,0)` et `(7,0)` en 7 × 7 libérées du
bit `0x400` ; les 759 objets de `start.data` (masque `0073b570`, empreinte
`modèle+0x13c`/`+0x13a`) ; cible `ani_sloth` 4 × 4, masque `0x46`.

Voisinage utile (relevé sur la grille reconstruite) : `env_tree_m` (0,0)
`0x46`, `env_tree_balls` (1,2) `0x46`, mur `fun_stonedrawingwall` (4..6,3..5)
`0x46`, routes `0x802` en `x = 7` (y 3..6) et `y = 6` (x 0..7).

| Étape | Résultat |
|---|---|
| `00497504` sur `(-159, -370)` | case `(-18, -12)` |
| `004da8c4`, borne | `(0, 0)` |
| `00531dc4`, plus proche empreinte sans `0x400` | `(0, 0)` (distance 0) |
| `0065d4f0`, limite `max(4, 4+1) = 5` | aucun (mur, routes, deux arbres) |
| `0065d4f0`, limite `100` (`004d5a1c`, `param_8 = -1` → `iVar3 = 100`) | **`(8, 0)`** |

## 5. Rejeu mesuré (cache `/var/tmp/reborn-p55.qVWSpREh`)

| Départ | Proposition |
|---|---|
| `(-56, 147)` (ancre du village, lots 97) | `(8, 3)` |
| `(49, 49)` (initialiseur statique, lot 127) | `(10, 3)` |
| `(-18, -12)` (cadrage du panneau, ce lot) | **`(8, 0)`** |

Sortie du client :

```
Contrôle P19 depuis [-18, -12] vers (8,0), sans achat.
```

## 6. Correctif

`crates/reborn-app/src/loading/village.rs` : `CAMERA_CELL` (case `(49, 49)`)
est remplacée par `PANEL_ANCHOR = [-159., -370.]` (00552ddc, `DAT_019acfa4`/
`DAT_019acfb0`), passé à `GRID.cell` comme le fait `00497504`. `CENTER`
(`(-56, 147)`, ancre de rendu) est inchangé.

`crates/reborn-core/src/village.rs` : le rejeu du profil neuf part de
`(-18, -12)` et fixe `(8, 0)` ; le test porte aussi les deux arbres du
voisinage, présents dans `start.data`.

## 7. Limites

- La borne `(-18, -12) → (0, 0)` rend le résultat **indépendant** de la valeur
  exacte du cadrage : tout centre caméra négatif (dpi standard ou non) donne
  `(0, 0)` puis `(8, 0)`. Ce qui compte est qu'un panneau de la famille
  boutique ait été ouvert avant l'habitat — établi par la fiche 3 de P19.
- `U036` (case attendue par l'original) reste tranchée par l'essai du
  propriétaire : aucune capture de l'original n'est exploitable ici.
- `U037` (présence d'un `IceAgeMap` au premier chargement) **compte** depuis
  `(0, 0)` : la branche filtrée de `004bba68` ne crée plus le mur ni les
  routes, l'empreinte `(0, 0)` reste libre et la proposition devient `(0, 0)`
  pour les seuils 1 à 4 (`param_3 = 1`). Le chargement sans fichier
  (`004c4628`, `param_3 = 0`) crée tout et donne `(8, 0)`. Le client suit la
  branche `param_3 = 0` (profil neuf, `004b5114` n'écrit le fichier qu'à la fin
  de l'étape de chargement).
