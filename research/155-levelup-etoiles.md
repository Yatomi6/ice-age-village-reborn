# 155 — Panneau 0xb : couverture exacte et étoiles bleues

Reprise après le retour propriétaire du 30 décembre :

> « Ce n'est toujours pas bon : **ça couvre vraiment tout l'écran**, et
> **il manque l'animation des étoiles bleues**. »

Sources : dump `~/tmp/reborn-exports/all.txt` (`00743f98`, `004a6240`,
`004c135c`, `0054313c`, `0055e500`, `0055e820`, `005e0850` cas `0xb`,
`00553e64`), table `19_011.bin` (74 fiches), plans `24_001`, `30_001`,
`36_004`, `28_002`, `28_000`, `24_004` et toutes les tables `19_*.bin` du
cache local. Aucune capture.

## 1. La couverture : ce que dit la source, au chiffre près

### Les deux axes sont étirés

`FUN_0054313c` (ligne 291992) lit un seul mot de la fiche (`lVar6 + 0x38`,
donc `word[28]`) et l'étire sur **les deux axes** :

```
fVar11 = 1.0; fVar10 = 1.0;
if ((word[28] & 1) != 0) fVar10 = *(float *)(UI + 0x824) / DAT_019860d0;
if ((word[28] >> 1) & 1) fVar11 = *(float *)(UI + 0x828) / DAT_019860d0;
```

La fiche 0 de `19_011` porte `word[28] = 3` (les deux bits) ; aucune autre
fiche de la table n'a ce mot non nul. L'image `30_001` frame 0 (`783 × 591`)
est donc étirée sur la largeur **et** la hauteur.

### Les valeurs exactes de `DAT_01986960` / `DAT_0198695c`

`FUN_00743f98` (ligne 516873), appelé à chaque changement de surface :

```
DAT_0198695c = 0x280;
iVar1 = 0x280;
si (w==0x140) ou (w==0x400 && h==0x300) ou (w==0x800 && h==0x600)
   ou (w==0x400 && h==0x300) ou (w==0xa00 && h==0x708) : iVar1 = 0x300, 5c = 0x300
si (w==0x400 && h==0x2d0) ou (w==0x500 && h==0x3c0) : iVar1 = 0x2d0, 5c = 0x2d0
DAT_01986960 = w * iVar1 / h;
```

Hors résolutions spéciales (1024 × 768, 1024 × 720, 2048 × 1536, 1280 × 960,
2560 × 1800), `DAT_0198695c = 640` et `DAT_01986960 = w × 640 / h`, exactement
le canevas logique de `Hud::draw` (`w = size[0] × 640 / size[1]`, hauteur
`REFERENCE_HEIGHT = 640`). `004c135c` (ligne 248671, fin) pose alors
`UI+0x824 = DAT_01986960 / 960` et `UI+0x828 = DAT_0198695c / 640 = 1,0`.

Aux résolutions spéciales, le canevas logique est plus haut (`768` ou `720`)
mais les rapports restent identiques : notre `unit = (size[0] / w, size[1] /
640)` multiplie l'étirement par `w / 960` et `640 / 640` et redonne le même
résultat en pixels que le canevas `(w, 768)` de l'original.

### Le diviseur `DAT_019860d0`

`004a62…` (ligne 240879) pose `DAT_019860d0` :

| condition sur le canevas logique | `DAT_019860d0` |
|---|---|
| `min(DAT_01986960, DAT_0198695c) < 0x141` (321) | `0x3f000000` = 0,5 |
| `max(DAT_01986960, DAT_0198695c) > 0x7ff` (2047) | `0x40000000` = 2,0 |
| sinon | 1,0 |

`0054313c` divise **chaque** facteur par cette valeur. Le lot précédent
n'avait pas appliqué le cas `2,0` : sur un canevas logique très large
(au-delà de 2047, soit un écran plus large que 3,2:1), le fond original est
deux fois plus petit que le nôtre. Correctif ajouté dans `stretch()` (avec
test), neutre sur toutes les résolutions courantes.

### La part d'écran couverte est une constante

Avec l'étirement sur les deux axes et `DAT_019860d0 = 1,0` :

```
largeur à l'écran = 783 × (w / 960)   →  783 / 960 = 81,56 % de w
hauteur à l'écran = 591 × (640 / 640) →  591 / 640 = 92,34 % de 640
```

Ces deux parts sont **indépendantes de la résolution** (16:9, 16:10, 4:3,
960 × 640 comme 1920 × 1080). Le fond est centré sur son ancre
(`anchor(0) = (480 × w / 960, 319)`, soit le centre exact de l'écran : 568,5
pour `w = 1137` ; les décalages de fmodule `-391, -295` suivent l'échelle).
`0054313c` ne centre rien d'autre : le centrage vient de l'ancre
`0055332c` déjà reproduite.

Conclusion : la couverture de 81,6 % × 92,3 % **est** celle de la source.
Pour un écran 16:9, le panneau laisse 18 % de largeur et 7,7 % de hauteur de
décor visible ; il ne peut pas couvrir davantage sans changer
`word[28]`, `word[26]` ou l'image `30_001`. L'écart perçu par le
propriétaire ne vient donc pas de `stretch()` (sauf profil > 2047 : corrigé).

## 2. Les étoiles bleues : où elles sont dans l'APK, et pourquoi elles manquent

### Inventaire de ce qui existe

1. **`24_001` (sprite 1)**, anims **7 à 19** : couronnes et éclatements de
   petites étoiles bleues (8 modules `img` de 8 × 7 px, frames 25–32 ;
   puis couronnes 34–43, 45–54, 55–66, 110–128, 129–148, mêlées aux
   particules `FillRect` 255). Ce sont les seules animations « étoiles
   bleues » animées du paquet.
2. **`36_004` (sprite 604)**, quatre frames **statiques** d'étoile bleue à
   bord blanc : 23 et 24 (`83 × 77`), 42 (`65 × 66`), 61 (`47 × 46`). Elles
   n'appartiennent à aucune animation (`anims` 0 à 20 = étincelles
   12/13/14 ou mots `LEVEL` par langue).
3. **`19_011`** : `word[7]` ne vaut que `-1` (toutes les autres fiches) ou
   `2` à `6` (les onze fiches 62–72, étincelles blanches `22/23/24`).
   `005e0850` cas `0xb` n'écrit jamais `word[7]`.
4. Balayage de **toutes** les tables `19_*.bin` du cache pour `sprite 1` et
   `word[7] >= 7` :

   | table | fiche | `anim` | position | panneau |
   |---|---|---|---|---|
   | `19_094` | 2 | 9 | 482, 212 | `0x5e` (félicitations collection, `007dc548`) |
   | `19_101` | 1–8 | 12–19 | haut de l'écran | `0x65` (cérémonie VIP, `00527efc`) |
   | `19_106` | 93 | 9 | 692, 367 | `0x6a` (`004d06c0`) |

   Aucune ligne de `19_011` ne porte ces animations, et aucune table d'un
   panneau ouvert par `00526f88` (`0xb`) ni par `004e7784` ne les contient.
5. Les quatre frames statiques de `36_004` ne sont référencées par **aucune**
   table `19_*.bin` (balayage `word[5] == 604`).

### Conséquence

Il n'existe **aucune source** (fiche, `word[7]`, position, ordre) pour une
animation d'étoiles bleues dans le panneau `0xb` : ni la table `19_011`, ni
`005e0850` cas `0xb`, ni `0055e500`/`0055e820`, ni `0054313c`. Les seules
étoiles bleues du jeu appartiennent aux panneaux `0x5e`, `0x65` et `0x6a`.
Conformément à la règle d'or, le client ne les peint pas.

**Proposition d'entrée `UNKNOWNS`** (fichier partagé, à inscrire par
l'intégrateur) : « panneau 0xb : animation d'étoiles bleues (24_001 anims
7–19 ou 36_004 frames 23/24/42/61) — aucune fiche de `19_011`, aucune
écriture `word[7]` dans `005e0850` cas `0xb` ; à rattacher à un éventuel
effet GLLib hors table (non identifié) ».

## 3. Correctif et tests

`crates/reborn-app/src/loading/level_up.rs` :

- `stretch_divisor(width, height)` : `DAT_019860d0` (0,5 sous 321 px, 2,0
  au-delà de 2047, 1,0 sinon) ; `stretch()` divise les deux facteurs.
- test `level_up_background_share_is_const_across_resolutions` : la part
  de largeur/hausseur couverte reste `783/960` × `591/640` de 960 à 2047 px
  de large, et le diviseur 2,0 s'applique à 2560 px.

## 4. Limites

- Aucune capture (consigne) : la couverture reste calculée.
- Les étoiles bleues du panneau `0xb` n'ont pas de source : rien de peint.
- `table_ratio` (`004bfe7c`) des paquets `24/28/30/36` toujours non extrait
  (U038).
