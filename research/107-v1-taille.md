# 107 — Taille des occupants du village : `DAT_019ac320`, le 2,0 du groupe /46 et le 0,75

Complète [106](106-v1-marcheurs.md) §5. Tranche le seul écart resté ouvert de
V1 : l'échelle de dessin des deux marcheurs. Toutes les valeurs viennent du
dump privé (`~/tmp/reborn-exports/all.txt`) ; aucune capture.

## 1. `DAT_019ac320` est le zoom de la scène, pas 1,0

Le champ n'est pas une constante : c'est le facteur de zoom de la
transformation d'écran. `00869bcc` (projection, appelée par `0073c1b0`) lit
`msg[0xe]`, soit `+0x38` de `DAT_019ac2e8` — et `0x19ac2e8 + 0x38 = 0x19ac320`.
`00869bcc` calcule `(*point − *msg) × msg[0xe] + msg[0x14]`, c'est-à-dire
`(monde − centre) × zoom + ancre` : `DAT_019ac320` **est** le zoom que notre
client passe à `screen()`.

Bornes et écritures relevées (toutes dans le dump) :

| Adresse | Écriture | Effet |
| --- | --- | --- |
| `004a5bb0` (l. 240885) | `*(u64*)(UI+0x8c4) = 0x3fd9999a_3f333333` | `UI+0x8c4 = 0,7` (mini), `UI+0x8c8 = 1,7` (maxi) |
| `005f14a4` | `DAT_019ac320 = *(float*)(UI+0x8c4)` | remise au zoom mini |
| `0052ef18` | `DAT_019ac320 = (dist₂/dist₁) × DAT_019ac340`, borné par `[UI+0x8c4, UI+0x8c8]` | pincement à deux doigts |
| `00552ddc` | `0x3f333333` (0,7) si `UI+0x11fe8` nul, sinon `0x3fd9999a` (1,7) | bouton « village entier » |
| `00552ddc` fin | `DAT_019ac320 = *(float*)(UI+0x11e6c)` | restitution du zoom mémorisé |
| `004c…`/`0052…` (l. 231894, 255259) | `DAT_019ac320 = *(float*)(UI+0x8c8)` | entrée dans une vue secondaire |

Donc `DAT_019ac320 ∈ [0,7 ; 1,7]`, jamais 1,0 par construction. Le facteur
global `UI+0x11e50` qui le multiplie juste après dans `0071c050` vaut 1,0
(`0x3f800000`, seules écritures : `004a5bb0` l. 240570 et `0052f40c` l. 283307).

L'échelle du marcheur dans le binaire est donc exactement :

```
DAT_019ac320 × 1,0 × 0,75   // zoom courant de la scène × trois quarts
```

## 2. Le 2,0 de `006e21f8` n'entre pas dans le dessin du marcheur

`006e21f8(…, param_2, "/46"-chaîne, indice)` se termine par
`FUN_00795324(uVar5, param_2)` avec `uVar5 = 0x40000000` (2,0) pour `/46`
indices 3 à 7 quand `DAT_01986044` vaut 1. `00795324` écrit ce flottant en
`+0x254` de l'objet feuille créé par `004bfba0` (`0x368` octets) : c'est le
**facteur de feuille**, pas celui de l'entité du village.

Ce que `+0x254` alimente réellement :

- `00878b830` et `00878b868` : `largeur_frame × (+0x254)`,
  `hauteur_frame × (+0x254)` — la métrique des frames ;
- `00856608(…+0x250, …+0x254, …+600, sprite)`, appelée par `00714820`,
  `0073c2bc`, `0073de04` — le circuit « objet du village » (`004c78b8`) ;
- valeur initiale `1.0` posée par `004bfba0`, puis doublée ou divisée par deux
  selon les drapeaux `+0x2c3` bit 2 et `+0x31b`.

Or `0071c050` **ne lit jamais `+0x254`** : il pose l'échelle complète du sprite
d'un seul appel,
`FUN_008565e4(DAT_019ac320 × UI+0x11e50 × 0,75, sprite)`, et `008565e4`
n'écrit que `+0x10/+0x14` du sprite (échelle X et Y). Il n'y a ni `00856608`
ni lecture du facteur de feuille dans tout le corps de `0071c050`.

Conclusion : le 2,0 du profil `/46` est une **échelle de feuille** (métrique des
frames, chemin objet), pas une échelle de dessin de marcheur. Le rapporter au
marcheur en plus du 0,75 doublait sa taille — ce que le propriétaire a vu.

## 3. Le 0,75 n'est pas déjà dans le facteur de feuille

Le 0,75 est un littéral immédiat de `0071c050`, appliqué à la fin de la chaîne
de multiplication qui **contient déjà** `DAT_019ac320` et `UI+0x11e50` ; il ne
peut donc pas venir de `+0x254`, qui est une valeur distincte (2,0 pour `/46`)
et n'est pas lue ici. Les deux facteurs sont indépendants et le client doit
garder le 0,75 tel quel.

## 4. Correctif client

`crates/reborn-app/src/loading/walkers.rs` : `FACTOR` (2,0) disparaît, la
feuille du marcheur reçoit `SHEET_FACTOR = 1` — le champ `+0x254` du binaire
n'est pas dans l'échelle de `0071c050`. `SCALE` reste 0,75.
`crates/reborn-app/src/loading/village.rs` : `Sheet::with_factor(…, SHEET_FACTOR)`
pour les deux marcheurs. Aucun autre chemin n'est touché (les feuilles `/46`
indices 3 et 5 ne sont utilisées par aucune autre entité : `Sheet::load`
renvoie déjà `None` pour ces identifiants).

Résultat : `item.scale = zoom × 0,75`, exactement la formule de `0071c050`.

Le test `loading::village::walkers::tests::drawn_size_is_zoom_times_three_quarters`
est la seule vérification automatique possible ici ; **la comparaison visuelle
avec l'original reste à faire par le propriétaire** (aucune capture dans ce
lot, par consigne).

## 5. Ce qui reste non vérifié

- Le chemin objet (`004c78b8`) n'est pas dans le dump : notre client continue
  d'y appliquer `sheet.factor`. C'est hors périmètre de ce lot, mais la valeur
  exacte utilisée pour la scène (`0,5` d'après [79](79-hud-habitat.md)) mérite
  la même lecture ligne à ligne.
- L'écart entre le zoom de notre client (animation du passage 1 → 2,2,
  `006f3e5c` avec `0x400ccccd`) et la borne haute `1,7` de `DAT_019ac320` n'est
  pas traité : les objets ont la bonne taille d'après le propriétaire, donc le
  zoom du passage est conservé tel quel.
