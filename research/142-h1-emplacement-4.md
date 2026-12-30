# 142 — H1 : la case est (4, 7), hors des parcelles 7 × 7 du fichier

Écart **H1** (habitat du paresseux proposé au mauvais endroit). Quatrième
reprise, avec la zone délimitée par le propriétaire : « si on regarde les
chemins comme un **L**, l'habitat est **à sa gauche** » et « en dessous à
gauche de la peinture murale ». L'habitat rendu par le client était `(8, 0)`
(après `(8, 3)` et `(10, 3)`, trois valeurs refusées).

Sources : `libiceage.so` ARM64 privé (dump des 20 233 fonctions, `tools/cases.py`),
la table `21_001` du cache, `start.data` du cache, et **la sauvegarde d'origine
du propriétaire** `~/iav-save/IceAgeMap` (457 objets, format `IceAgeMap` chiffré).

## 1. La liste des quatre candidates est vide

La consigne proposait `(4,4)`, `(3,5)`, `(4,5)` et `(5,5)` comme seules cases
« à gauche du L et en dessous de la peinture » de la première parcelle. Elles
sont **toutes impossibles**, deux fois :

1. **Empreinte.** `ani_sloth` (`21_001`) est `4 × 4` ; `00714304` écrit
   `+0x288/+0x28c` depuis `modèle+0x13c`/`+0x13a`. `00531dc4` exige une
   empreinte **entièrement** libre du bit `0x400`
   (`0065d178(grille, x, y, +0x288, +0x28c, 0x400, 1, 0x400)`) et `0065d4f0`
   teste `masque | 0x606`, qui contient `0x400`. Pour `y = 4` ou `5`,
   l'empreinte descend jusqu'à `y = 7` ou `8` : hors des deux parcelles, donc
   refusée.
2. **Collision.** `(4,4)`, `(4,5)` et `(5,5)` recouvrent le mur
   `fun_stonedrawingwall` `3 × 3` en `(4,3)` → cases `(4..6, 3..5)`, masque
   `0x46`.

Balayage exhaustif (test `the_four_candidates_are_never_proposed`) : aucune de
ces quatre cases n'est rendue par la chaîne, pour aucun départ.

## 2. La preuve directe : la sauvegarde d'origine place `ani_sloth` en `(4, 7)`

`~/iav-save/IceAgeMap` (déchiffré par `reborn_formats::save::SaveFile::decode`)
contient 457 objets. Hors les sept entrées propres à la session
(`land_lock` ×5, `panorama`, `deco_deformingicewall`), **449 des 456 objets sont
mot pour mot ceux de `start.data`** : c'est un parcours du profil neuf, carte du
fichier `start.data`. Or :

| Objet | Case | État |
|---|---|---|
| `ani_sloth` | **`(4, 7)`** | `word_0 = 2`, horodatage 1 798 419 894 451 |
| `land_lock` | `(0,0)`, `(7,0)` | `word_0 = 1` (parcelles ouvertes) |
| `land_lock` | `(0,14)`, `(14,0)`, `(7,14)` | `word_0 = 0` (verrouillées) |
| `fun_stonedrawingwall` | `(4, 3)` | idem `start.data` |

`(4, 7)` vérifie les trois descriptions du propriétaire, avec la projection du
binaire (`0065bfd0`/`0065c000`, `0065c000 = 12(x+y)` et `0065bfd0 = 24(x−y)`) :

| Repère | Écran | Comparaison |
|---|---|---|
| peinture `(4,3)` | `(24, 84)` | — |
| **`(4,7)`** | `(-72, 132)` | `X` plus petit (gauche), `Y` plus grand (dessous) |
| colonne du L `x = 7` | `X` de 96 à 24 | `-72` est à gauche |
| rangée du L `y = 6` | — | `y = 7` est **au-delà** du chemin |

## 3. Les deux maillons qui manquaient

### 3.1 Les parcelles ouvertes descendent à `y = 13`, pas `y = 6`

`004bba68` libère le bit `0x400` sur `7 × 7`
(`0065cf68(grille, x, y, 7, 7, 0x400)`, `004bbe6c`/`004bbe70`) — c'est la seule
ouverture prise en compte par les lots 97 à 139, d'où la conclusion « `y ≥ 7`
est hors d'atteinte ». Mais `004c743c` (appelée par `00536708`, `005060c8` et
`00537514`) reprend **chaque** `land_lock` laissé par `004bba68` avec
`+0xe4 = 1` et libère à nouveau `0x400` avec l'empreinte du modèle (99,0) :

```c
FUN_0065cf68(*(undefined8 *)(param_1 + 0x458), x, y,
             *(short *)(lVar2 + 0x13c),   /* 7  */
             *(short *)(lVar2 + 0x13a),   /* 14 */
             0x400);
```

`0068455c` écrit `7` puis `14` dans ce modèle (aucun modèle n'a ce nom dans
`21_001`, il est créé en mémoire ; [126](126-parcelles-blanc.md) et
[139](139-h1-emplacement-3.md) §5). La zone ouverte couvre donc
`x ∈ [0, 13]`, `y ∈ [0, 13]` : `(4, 7)` y est légal, et son empreinte
`(4..7, 7..10)` ne touche ni le mur ni les routes.

### 3.2 Le centre caméra vaut l'ancre du village, pas le cadrage du panneau

`00497504` lit `DAT_019ac348`, que `00552ddc` remplit avec l'ancre courante
**au moment où le compteur `UI+0x11fe0` passe de 0 à 1**. Le cadrage
`(-159, -370)` n'est écrit que dans l'ancre (`DAT_019ac2e8`), et la fermeture
`00552ddc(UI, 0)` **restitue l'ancre mémorisée en `UI+0x1e28`** dès que le
compteur retombe à zéro :

```c
if ((param_2 & 1) == 0) {
  iVar3 = *piVar1;
  *piVar1 = iVar3 - 1;
  if (iVar3 - 1 != 0 && 0 < iVar3) return;   /* rien tant que le compteur > 0 */
  /* sinon l'ancre et le zoom mémorisés reviennent */
}
```

Le panneau de l'habitat `0x0d` s'ouvre ici avec le compteur à zéro (le panneau
boutique `0x13` a été ouvert **puis refermé** : c'est lui qui a mémorisé
l'ancre du village en `UI+0x1e28`). `00497504(-56, 147)` →
`0065bf68`/`0065bf9c` → **case `(4, 7)`** : `(int)(-56/48 + 147/24) = 4`,
`(int)(147/24 + 56/48) = 7`. C'est exactement la case de la sauvegarde.

## 4. Rejeu et résultat

| Étape | Valeur |
|---|---|
| `00497504` sur l'ancre `(-56, 147)` | case `(4, 7)` |
| `004da8c4` borne | `(4, 7)` |
| `00531dc4` (empreinte `4 × 4` sans `0x400`, la plus proche) | `(4, 7)`, distance 0 |
| `0065d4f0` limite `max(4, 4 + 1) = 5` | `(4, 7)` (mur, routes et arbres hors empreinte) |
| `0065d4f0` limite `100` (`004d5a1c`, `param_8 = -1`) | **`(4, 7)`** |
| `0073c23c(objet, 4, 7)` | pivot `project(8, 11)` = `(-72, 228)` |

Sortie du client :

```
Contrôle P19 depuis [4, 7] vers (4,7), sans achat.
```

## 5. Changements

- `crates/reborn-core/src/tutorial.rs` : `first_habitat_anchor_filtered` libère,
  après les `7 × 7` de `004bba68`, les `7 × 14` de `004c743c` (marqueurs
  `land_lock`, empreinte du modèle (99,0)).
- `crates/reborn-app/src/loading/village.rs` : le départ de la pose est la case
  de l'ancre du village `CENTER` `(-56, 147)` — `(4, 7)` — au lieu du cadrage
  `(-159, -370)` de `00552ddc` ; la constante `PANEL_ANCHOR` disparaît.
- `crates/reborn-core/src/village.rs` : `fresh_profile_replay_proposes_4_7`
  remplace `…8_0` ; `fresh_profile_stays_inside_the_opened_parcels` (borne
  `y ≤ 13`) remplace `…never_reaches_beyond_the_road` ;
  `the_four_candidates_are_never_proposed` verrouille la démonstration du §1.

## 6. Ce qui reste ouvert

- Le maillon « compteur à zéro à l'ouverture de `0x0d` » n'est pas lu dans un
  trace d'exécution : `00526870` (bouton qui referme `0x15` puis ouvre `0x0d`)
  et la fermeture de `0x13` par `004bcc38` → `00552ddc(UI, 0)` le permettent
  tous les deux, et la sauvegarde d'origine le confirme ; le chemin exact du
  tutoriel (boutique ouverte puis refermée) reste à confirmer sur l'APK.
- `00531dc4` garde ici l'origine (distance nulle) : la valeur ne dépend pas du
  départage des égalités.
