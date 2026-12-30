# 162 — Panneau `0xb` : ce qui couvre l'écran, et où sont les étoiles bleues

Reprise de [155](155-levelup-etoiles.md) après le retour propriétaire du
30 décembre :

> « Le panneau doit normalement **prendre tout l'écran**, et **les étoiles
> bleues d'XP doivent apparaître**. »

Sources : dump `~/tmp/reborn-exports/all.txt` (Ghidra), `libiceage.so` ARM64
de l'APK du propriétaire (adresses Ghidra = ELF + `0x100000`), tables du cache
local (`blobs/19_011.bin`, `meta/24_001.bin`, `meta/36_004.bin`,
`textures/*.png`). **Aucune capture.**

## 1. La chaîne, dans l'ordre

| Étape | Adresse | Effet |
|---|---|---|
| montée de niveau | `00526f88` (ligne 279918) | niveau `+1`, barème `21_000`, `UI+0xb08` = palier, puis `00497640(UI, 0xb, 0, 1)` (ligne 280053) |
| ouverture | `00497640` cas `0xb` (`switchD_…_caseD_2`) | `UI+0x8f4 = 2`, `UI+0x8f8 = 0`, `UI+0xa48 = horloge` ; `007442f0(1)` = coquille vide (`size=4`, `return`) ; `UI+0x17a0[0xb] = 1` ; puis `0055328c` (copie de la table) et `005e0850` cas `0xb` |
| initialisation | `005e0850` cas `0xb` (l. 310752–311452) | fiche 8 éteinte, planche 9 → frame `0xb7` (`0xb8` en monde dino), `004cbf70` sur 10/12/15/19/21, fiches 11 et 16 éteintes, zone 18 armée, bouton 17 rallumé, `006563b4(…, 004d1858)`, layout des cases (`00553a9c`), puis `005eff4c` : frame du mot `LEVEL` et centrage des chiffres |
| rendu de l'image | `004a5bb0` → `0049d4c8` → `005f4b2c` → `005f68d0` | `00553e64` avance les animations de **tous** les panneaux ouverts ; `005f68d0` parcourt la pile, du panneau `0` (HUD) au panneau du sommet |
| rendu du panneau | `0055e500(UI, panneau)` | fiche par fiche : type 1 → `0054313c` si `word[10] != 0` ; type 4 → `005df108` ; type 7 → `0055e820` |

Ce que la source peint pour `0xb`, dans cet ordre : fond `30_001` frame 0
(fiche 0, étiré), mot `LEVEL` et chiffres (fiches 4 à 7, `36_004`), planche
`28_002` frame 183 (fiche 9), décor `28_002` frame 85 (fiche 14, **bornes
nulles** → rien), bouton `28_000` frame 27 (fiche 17), les onze étincelles
`24_001` (fiches 62 à 72), les cases de déblocage (fiches 47 à 61, branche
`0165a418`, recherche 138) et les textes `MainContinue` /
`MessageLevel_%i` (fiches 18 et 23).

## 2. Point 1 — rien d'autre que le fond ne couvre l'écran

### 2.1 Aucun rectangle plein écran pour `0xb`

`005f68d0` est le seul producteur de rectangle de la pile. Son `switch` range
`0xb` dans le groupe `case 2, 5, 6, 7, 0xb, 0xd, 0x13, 0x14, 0x15, 0x16, …`
(l. 319347–319351) qui se termine par `break` : **aucun `FUN_00740224`**. Les seuls
rectangles pleins écran de la fonction visent `0x1e`, `0x2c`, `0x39`
(`0x66ffffff`) et `0x0c`, `0x12` (`0xaf110000`) ; le dernier, hors boucle,
n'est posé que si `FUN_00496fc4()` rend 1.

Les 21 appels à `FUN_00740224` du dump ont été relus un par un : `004c8b64`
(écran de chargement, `0xff000000`), `0052adb0` et `00533bb4` (autres
panneaux), `0061e5f0` (crédits), `005f4b2c` (`0xffffffff`), `005f68d0`
(ci-dessus). **Aucun ne dépend du panneau `0xb`.**

### 2.2 Aucune autre fiche étirée

`0054313c` n'étire que sur `word[28]` : bit 0 → `UI+0x824 / DAT_019860d0`,
bit 1 → `UI+0x828 / DAT_019860d0`. Balayage des 74 fiches de `19_011` :
`word[28]` vaut `3` pour la fiche 0 et `0` partout ailleurs. La fiche 14
(`28_002` frame 85) n'a ni module ni bornes ; `19_011` ne porte que cette
image de fond, et `30_001` ne compte **qu'une frame**.

L'image `30_001` frame 0 fait `783 × 591`, bornes `(-391, -295)`, et elle est
**opaque** (alpha 209 à 255 aux quatre coins, bordure noire, intérieur crème
`229, 220, 190`). Ce n'est donc pas un cadre transparent sur un décor plus
grand : l'image est le panneau, à sa taille.

### 2.3 Ce qui reste visible est la scène et le HUD

`005f68d0` commence sa boucle par l'entrée 0 de la pile (le panneau `0`,
table `19_000`) : `0055e500(UI, 0)` est appelé **avant** `0055e500(UI, 0xb)`.
La condition du cas 0 (l. 319325–319341) énumère les panneaux qui masquent P0
(`0x17a8`, `0x17a9`, `0x17ac`, `0x17b0`, `0x17b1`, `0x17b2`, `0x17b3`, `0x17b4`,
`0x17b8`, `0x17b9`, `0x17ba`, `0x17be`, `0x17c1`, `0x17c2`, `0x17d0`, `0x17d5`,
`0x17f1`, `0x17f8`, `0x17fd`, `0x11fed`, …) : `0x17a0 + 0xb = 0x17ab` **n'y
figure pas**, P0 reste donc peinte sous `0xb`. La scène du village est peinte
avant `005f4b2c`. Rien ne coupe ni ne désactive l'une ou l'autre : `00526f88`
ne touche ni `UI+0x950`, ni `UI+0x11e50`, ni un drapeau de scène (seul
`UI+0x11fec` passe à 1), et `00497640` cas `0xb` ne pose que `UI+0x8f4 = 2`
(le fondu de 350 ms) et `UI+0xa48`.

### 2.4 Conclusion du point 1

La couverture de la source est **81,56 % × 92,34 %** (constante, cf. 155) et
la marge montre le village et le HUD. Le client fait exactement cela ; aucune
valeur de la source ne permet de peindre davantage sans en inventer une.
Entrée `UNKNOWNS` proposée à l'intégrateur :

> panneau `0xb` : la marge de 18 % × 7,7 % autour du fond `30_001` (783 × 591)
> laisse voir la scène et P0. Aucun voile (`005f68d0` cas `0xb` = `break`),
> aucune autre fiche étirée (`word[28] = 0` pour les 73 autres), aucune
> seconde frame de `30_001`. Si l'original couvre vraiment tout l'écran, le
> producteur n'est pas dans `19_011` ni dans la pile des panneaux.

## 3. Point 2 — les étoiles bleues

### 3.1 Ce que contiennent réellement les deux sprites

| Sprite | Élément | Taille | Couleur mesurée |
|---|---|---|---|
| `24_001` | anim 2–6, frames 22 / 23 / 24 | 79×109, 63×87, 41×57 | **blanc crème** (187, 187, 173) |
| `24_001` | anim 7, frames 25–32 (8 modules de 8×7) | 34×33 | **bleu** (65, 162, 223) |
| `24_001` | anims 12–19, frames 110–128 et 129–148 | 8 modules | bleu |
| `36_004` | frames 23, 24 | 83×77 | **bleu** (114, 191, 245) |
| `36_004` | frame 42 | 65×66 | bleu (129, 194, 243) |
| `36_004` | frame 61 | 47×46 | bleu (231, 238, 249) |
| `36_004` | **anim 9** (23–41), **anim 10** (42–60), **anim 11** (61–79) | 19 frames chacune | bleu |
| `36_004` | frame 90 (mot `LEVEL` de l'écran `0xb`, table `0165b840`) | 227×73 | orange (235, 178, 89) |
| `36_004` | frame 94 (mot de `19_101` fiche 14, panneau `0x65`) | 311×45 | **bleu** (116, 180, 242) |

Nouveauté de ce lot : `36_004` — le sprite du titre du panneau `0xb` —
contient **trois animations d'étoile bleue de 19 frames** (9, 10, 11), en plus
des frames isolées 23/24/42/61 déjà inventoriées.

### 3.2 Qui porte quoi (balayage des 113 tables `19_*.bin`)

| Animation | Porteurs |
|---|---|
| `24_001` anim 7 | aucun |
| `24_001` anim 9 | `19_094` fiche 2 (panneau `0x5e`), `19_106` fiche 93 (`0x6a`) |
| `24_001` anims 12–19 | `19_101` fiches 1 à 8 (panneau `0x65`) |
| `36_004` anims 9–11 | **aucun** |
| `36_004` frames 23/24/42/61 | **aucune fiche** |
| `24_004` anim 7 et anim 12 | `19_000` fiches 78 et 39 (HUD, coin bas droit / bas gauche) — mais anims **statiques** d'une seule frame (6 et 22), ce ne sont pas des étoiles |

`19_011` ne cite `24_001` qu'avec les anims 2 à 6 (fiches 62 à 72, crème) et
`36_004` qu'avec `word[7] = -1`.

### 3.3 Aucune cascade après `0xb`

- `00526f88` n'ouvre que `0xb` (un seul `00497640` dans la fonction).
- `0x65` n'est ouvert que par `00527efc`, appelé par `004e0efc` sur une
  condition de VIP (`*(int *)(lVar1 + 100) == 2`, son `sfx_ui_gold_vip_cue`) —
  jamais par la montée de niveau.
- `004d1858` (bouton CONTINUE) ferme `0xb` (`004bcc38(UI, 0xb, 0)`), appelle
  `004c9264`, `004e7784(UI, chaîne, niveau)`, `004fd880`, `004fd9e8` puis
  `sfx_ui_confirm`. `004e7784` (35 700 octets) ne se décompile pas (timeout) ;
  ses instructions `BL` scannées dans `libiceage.so` visent `00741c3c`,
  `00742de4`, `00743b50`, `0075bfd0`, `0075c000`, `007869b0`, `007c5240`,
  `007f36cc`, `007f3c24`, `007f3dfc`, `0081b24c`, `0081ed54`, `0081ed8c`,
  `0082ea74`, `0083cdfc` : ni `00497640` ni `004bcc38`. Il n'ouvre donc aucun
  panneau immédiatement.
- `005f4b2c` et `005f68d0` ne testent `UI+0x11e84 == 0xb` que pour des textes.

### 3.4 Conclusion du point 2

Le panneau `0xb` n'a **aucune** étoile bleue dans sa table : ses onze fiches
animées jouent `24_001` anims 2–6, frames 22/23/24, blanc crème. Les étoiles
bleues existent bel et bien (`24_001` anims 7–19 ; `36_004` anims 9–11 et
frames 23/24/42/61) mais **aucune fiche de `19_011` ne les cite** et aucune
écriture de `word[7]` de `005e0850` cas `0xb` ne les pose.

Le sprite du titre (`36_004`) porte pourtant trois animations d'étoile bleue
de 19 frames qu'**aucune** table `19_*.bin` n'utilise : elles doivent être
jouées par du code, hors du système de fiches (probablement un effet GLLib,
comme le lecteur d'effet `+0x118` de `46_000` déjà rencontré en recherche 85).
C'est la piste précise qui manque.

Entrée `UNKNOWNS` proposée à l'intégrateur :

> panneau `0xb` : animation d'étoiles bleues. Deux candidats mesurés :
> `24_001` anims 7–19 (petites étoiles bleues 8×7) et `36_004` anims 9–11
> (étoile bleue 19 frames, 83×77 → 47×46). Aucune fiche, aucune écriture de
> `word[7]`, aucun appel à `0054313c` ne les porte pour `0xb` ; à rattacher à
> un émetteur hors table non identifié.

## 4. Changements dans le client

`crates/reborn-app/src/loading/level_up.rs` :

- en-tête du module complété : ordre du rendu, absence de voile, absence
  d'autre fiche étirée, inventaire des animations d'étoile ;
- test `level_up_only_the_background_stretches_with_the_screen` : sur les
  74 fiches de `19_011`, seule la fiche 0 porte `word[28] = 3` ; `stretch()`
  vaut `(w/960, 1)` pour elle et `(1, 1)` pour les autres, à 960, 1137 et
  1422 px de large, et `(2048/960/2, 0,5)` au-delà de 2047 ;
- test `level_up_has_no_blue_star_animation_in_its_table` : les onze fiches
  animées du panneau portent le sprite 1 avec des anims 2 à 6 ; aucune fiche
  ne porte `24_001` anims 7–19 ni `36_004` anims 9–11.

Aucune valeur de peinture ajoutée : la règle d'or s'applique.

## 5. Limites

- Aucune capture : la couverture reste calculée, les couleurs sont celles des
  PNG du cache (décodés depuis les textures ETC1 de l'APK).
- `004e7784` n'est pas décompilé ; seules ses cibles `BL` sont connues.
- `table_ratio` (`004bfe7c`) des paquets `24/28/30/36` toujours non extrait
  (U038).
- La lecture « `0165b840` indexé par écran » (11 → frame 90) et la lecture
  « indexé par langue » (recherche 132) restent distinctes : `UI+0x11e84` est
  bien un index d'écran (`0049b4d0`, `0049b428`), mais le lot n'a pas
  rouvert ce point, hors des deux questions posées.
