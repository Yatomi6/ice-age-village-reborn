# 167 — Panneau `0xb` : le canevas logique, et l'émetteur des étoiles

Suite de [162](162-levelup-etoiles-2.md) (intégrée en `7c0f0fa`). Deux
questions, deux réponses : le **canevas logique** réfute la piste du rognage
par la source (§1) ; l'**émetteur des étoiles** reste introuvable après six
nouvelles Recherches négatives (§2). Aucune peinture ajoutée : la règle d'or
s'applique.

Sources : dump `~/tmp/reborn-exports/all.txt` (Ghidra), `libiceage.so` ARM64
de l'APK du propriétaire (adresses Ghidra = ELF + `0x100000`), tables et
textures du cache local (`/var/tmp/reborn-p55.qVWSpREh`). Aucune capture de
l'original du panneau `0xb` n'existe.

## 1. Le canevas logique : `fit` par la hauteur, pas de rognage

`research/162` laissait ouverte la piste « l'original projette le canevas
960 × 640 sur un écran 960 × 600 en rognant 20 px en haut et 20 px en bas »,
ce qui aurait fait couvrir **98,5 %** de la hauteur au fond du panneau.
La source dit autre chose.

### 1.1 Le mapping du binaire

`FUN_00743f98(w_physique, h_physique)` (ligne 516873) est appelé à chaque
changement de surface :

```c
DAT_01986954 = param_1;             /* largeur physique  */
DAT_01986958 = param_2;             /* hauteur physique  */
DAT_0198695c = 0x280;  iVar1 = 0x280;               /* hauteur logique 640 */
if (w == 0x140)                  { iVar1 = 0x300; DAT_0198695c = 0x300; }
if (w == 0x400 && h == 0x300)    { iVar1 = 0x300; DAT_0198695c = 0x300; }
if (w == 0x400 && h == 0x2d0)    { iVar1 = 0x2d0; DAT_0198695c = 0x2d0; }
if (w == 0x800 && h == 0x600)    { iVar1 = 0x300; DAT_0198695c = 0x300; }
if (w == 0x500 && h == 0x3c0)    { iVar1 = 0x2d0; DAT_0198695c = 0x2d0; }
if (w == 0xa00 && h == 0x708)    { iVar1 = 0x300; DAT_0198695c = 0x300; }
DAT_01986960 = (int)((float)w * ((float)iVar1 / (float)h));
DAT_019b512c = (float)DAT_01986960 / (float)param_1;  /* = H_log / h */
```

Autrement dit : **la hauteur logique est fixée (640, 720 ou 768), et la
largeur logique est déduite du rapport écran** (`w_log = w × H_log / h`). Le
canevas logique couvre donc **tout** l'écran, sans bande et sans rognage. Ce
n'est ni un `letterbox`, ni un `crop` : c'est un `fit` par la hauteur dont la
largeur suit le format de l'écran.

La projection vers le physique le confirme : `FUN_0073f004` (ligne 513676,
`glScissor`) multiplie un rectangle logique par `DAT_01986954 /
DAT_01986960` en X et `DAT_01986958 / DAT_0198695c` en Y — exactement
l'inverse de la formule du dessus — et `0054313c` étire une fiche de
`UI+0x824 = DAT_01986960 / 960` et `UI+0x828 = DAT_0198695c / 640`
(`004c135c`, ligne 248789). Aucun des deux ne décale l'origine : l'offset
vertical reste nul.

### 1.2 Ce que devient le fond du panneau sur un écran 960 × 600

`w = 960, h = 600` n'est dans aucune des six résolutions spéciales :

| grandeur | valeur |
|---|---|
| hauteur logique `DAT_0198695c` | **640** |
| largeur logique `DAT_01986960` | `960 × 640 / 600 = 1024` |
| `UI+0x824` | `1024 / 960 = 1,0667` |
| `UI+0x828` | 1,0 |
| fond `30_001` frame 0 (`783 × 591`) | étiré en **835,2 × 591** |
| ancre de la fiche 0 (`480, 319`, `0055332c`) | `(512, 319)` |
| rectangle du fond dans le canevas | `x 94,4 → 929,6`, `y 23,5 → 614,5` |
| marge haute / basse | **23,5 px / 25,5 px** (canevas) |
| marge gauche / droite | 94,4 px / 94,4 px (canevas) |
| part de la hauteur couverte | `591 / 640 = 92,34 %` |

La piste du rognage annonçait une marge verticale de **4,5 px**. La source en
donne **23,5 px** — un facteur 5. **La piste est réfutée** : le fond du panneau
couvre 92,34 % de la hauteur, à toutes les résolutions, et les 18 % × 7,7 % de
marge laissent voir la scène et P0 (`research/162` §2.3).

### 1.3 Les résolutions spéciales changent la hauteur logique, pas le résultat

À 1024 × 768 (`w=0x400, h=0x300`), la hauteur logique passe à 768 et la
largeur logique vaut 1024 : `UI+0x828 = 768 / 640 = 1,2`, le fond est étiré en
`783 × 1,2 = 939,6` de haut sur un canevas de 768 — soit toujours 92,34 %.
C'est le résultat déjà consigné en `research/155` §1.2 : la part couverte est
invariante, seule la base de calcul change.

### 1.4 Le client fait déjà le même mapping

`crates/reborn-app/src/loading.rs` calcule
`w = screen[0] × (REFERENCE_HEIGHT / screen[1])` puis
`Viewport::new([w, 640], screen)` (`hud.rs:529`, `intro.rs:415`,
`village.rs:1442`) : `scale = (screen_w / w, screen_h / 640)` = `(h/640, h/640)`.
C'est la formule de `FUN_00743f98` restreinte au cas `H_log = 640`, et
`Viewport::project` n'applique aucun décalage (`offset = 0`). **Il n'y a donc
rien à corriger** : le `fit` du client est bien celui de l'original, et
remplacer `fit` par `crop` serait l'erreur.

Deux tests déterministes le verrouillent dans
`crates/reborn-app/src/loading/level_up.rs` :

- `level_up_logical_canvas_matches_00743f98` : la table des six résolutions
  spéciales et la formule `w_log = w × H_log / h` sur 960 × 600, 1137 × 640,
  1024 × 768, 2048 × 1536 ;
- `level_up_background_margin_on_a_960x600_screen` : le rectangle du fond dans
  le canevas 1024 × 640 (`y 23,5 → 614,5`, marges 23,5 / 25,5 et 94,4 / 94,4)
  et la part 92,34 % — la marge de 4,5 px qu'exigerait le rognage est
  explicitement rejetée.

## 2. Les étoiles bleues : six recherches négatives de plus

`research/162` §3 a établi qu'aucune fiche de `19_011` ne porte les
animations d'étoile bleue (`24_001` anims 7–19, `36_004` anims 9–11). Le
présent lot a cherché l'émetteur **hors table**, sans le trouver.

### 2.1 Aucun lecteur créé par le panneau ni par sa fermeture

Le motif de création d'un lecteur animé est
`p = operator_new(0x38); sheet = 006e1844(mgr, "/NN", idx); 00856494(p, &sheet, 0, 0);`
suivi de `0085664c(p, anim, boucles, force)`.

- `005e0850` cas `0xb` : **aucun** `operator_new(0x38)`, aucun `00856494`,
  aucun `0085664c`. Les seuls `/36` du cas servent à mesurer la largeur du mot
  et des chiffres : `006e1844(mgr, "/36", 4)` puis `0078b830(handle, frame)`
  (huit sites, `0x5eff98`…`0x5f0464`), rien d'autre. Le `006e1844(mgr, "/36", 4)`
  de `0x5e9584` appartient au **cas 8** (panneau `8`, `Quest`), pas à `0xb`.
- `004d1858` (CONTINUE) : aucune création de lecteur ; ses appels sont
  `004bcc38`, `004c9264`, `004e7784`, `004fd880`, `004fd9e8`, plus des
  services (`006c57b8`, `006ad270`, `00642f10`…).
- `004e7784` (non décompilé, 35 700 octets) : le balayage complet des `BL`
  vers `00856494` et `0085664c` dans `libiceage.so` ne trouve **aucun** site
  d'appel dans `0x3e7784..0x3f02f8` (ELF). Cette fonction ne crée ni ne
  démarre de lecteur : elle n'est donc pas l'émetteur non plus.

### 2.2 Aucun anim 9, 10 ou 11 ne part du chemin de la montée de niveau

Les 269 sites `BL 0085664c` du binaire ont été décodés (argument `w1` littéral
`MOVZ` dans les 14 instructions précédentes). Les sites qui passent **9**, **10**
ou **11** sont `0x682270`, `0x6da72c`, `0x704784`, `0x7216a0`, `0x721768` (10),
`0x722e38`, `0x73e2fc`, `0x8af72c`. **Aucun** n'appartient à
`00526f88`, `00497640`, `005e0850`, `005f4b2c`, `005f68d0`, `004d1858`,
`00553e64` ni `0055e500`.

### 2.3 La mise à jour par fiche n'anime rien de neuf

`005540c4` (37 644 octets, seule appelée par `00553e64`) ne contient **qu'un**
`0085664c`, avec l'animation 0 sur `UI+0x1da0` (`ligne 307201`). Pas de
créateur de lecteur, pas de `/24` ni `/36`.

Le seul autre `0085664c` du chemin de rendu est celui du lecteur d'effet
`*(UI+0x4c0)+0x120` (anim 3, `ligne 252482`), déjà documenté en
`research/85` : il concerne le lecteur `+0x118` de `46_000`, pas le panneau
`0xb`.

### 2.4 Le HUD ne porte pas l'animation

`19_000` (HUD, 137 fiches) ne contient que **deux** fiches animées :
fiches 39 et 78, sprite 4 (`24_004`), anims 12 et 7 — des animations d'**une
seule frame** (6 et 22), donc des images fixes, et deux étincelles de coin bas
droit / bas gauche. Les fiches 1 et 3 jouent `24_002` anim 1 (le bouton de
gauche). Rien qui ressemble à une étoile bleue, et rien qui dépende de
`UI+0x8f4 = 2`.

### 2.5 L'accès au sprite `/36` est un accès de mesure

Vingt-trois sites `adrp/add` chargent la chaîne `/36` (`0x155ceb4` dans le
`.so`) ; seize d'entre eux appellent `006e1844` dans les 25 instructions qui
suivent, et se répartissent en : huit mesures de largeur du cas `0xb`, un
lecteur du **cas 8** (`0x5e9584`, panneau `Quest`), et le reste hors du
panneau. Aucun n'ouvre un lecteur animé sur `36_004`.

### 2.6 Conclusion du point 2

Les trois animations d'étoile bleue de `36_004` (anims 9–11, 19 frames chacune,
`83 × 77` → `65 × 66` → `47 × 46`) et l'anim 7 de `24_001` (huit modules
`8 × 7`) restent **sans porteur** : aucune fiche, aucune écriture de `word[7]`,
aucun appel `0085664c`, aucun créateur de lecteur dans tout le chemin
`00526f88 → 00497640(0xb) → 005e0850 → 0055e500 → 004d1858`.

L'émetteur est donc soit dans un sous-système d'effets qui n'utilise pas les
lecteurs `0x38` (piste non instruite : le lecteur `+0x118` de `46_000` et ses
tables de particules), soit absent de l'APK que nous avons (le sprite est là,
le code qui le joue n'est atteint par aucun appel direct).

Entrées `UNKNOWNS` (reprises du lot 162, inchangées) :

> panneau `0xb` : la marge de 18 % × 7,7 % autour du fond `30_001` (783 × 591)
> laisse voir la scène et P0. **Nouveau (167)** : la marge est celle du canevas
> logique `fit` par la hauteur (`FUN_00743f98` : hauteur 640, largeur
> `w × 640 / h`), pas un rognage : sur un écran 960 × 600 le canevas est
> 1024 × 640 et la marge verticale vaut 23,5 px en haut et 25,5 px en bas, soit
> 92,34 % de la hauteur. Aucun voile (`005f68d0` cas `0xb` = `break`), aucune
> autre fiche étirée, aucune seconde frame de `30_001`. Si l'original couvre
> vraiment tout l'écran, le producteur n'est ni dans `19_011`, ni dans la pile
> des panneaux, ni dans le mapping du canevas.

> panneau `0xb` : animation d'étoiles bleues. Candidats mesurés : `24_001`
> anims 7–19 (petites étoiles bleues 8 × 7) et `36_004` anims 9–11 (étoile
> bleue 19 frames, 83 × 77 → 47 × 46). Aucune fiche, aucune écriture de
> `word[7]`, aucun `0085664c`, aucun créateur de lecteur dans le chemin du
> panneau (167 §2). Émetteur hors table non identifié.

## 3. Limites

- Aucune capture de l'original du panneau `0xb` : la marge de 23,5 px est
  **calculée** depuis la source (canevas, ancre, bordures), pas mesurée.
- `004e7784` reste non décompilé ; seule l'absence de ses cibles `BL` vers
  `00856494`/`0085664c` est établie.
- Le sous-système d'effets `+0x118` (`46_000`) n'a pas été suivi jusqu'à ses
  tables de particules.
- `table_ratio` (`004bfe7c`) des paquets `24/28/30/36` toujours non extrait
  (U038).
