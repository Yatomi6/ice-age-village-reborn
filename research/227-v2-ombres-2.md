# 227 — `v2-ombres-2` : l'ombre des oiseaux est une créature de type 1

Vérifié sur `libiceage.so` (Ghidra = vaddr ELF + `0x100000`) et sur les captures
de l'original (`~/iav-validation/orig/iav_screen*.png`, hors dépôt).

## 1. Le dessin du Critter ne dessine qu'une image

`00713b44` (ELF `0x613b44 → 0x613e34`) : un seul nœud `[this+0x110]`, un seul
`setPosition` (`0x7565dc`, `0x613d64`), un seul rendu (`0x756964` = `00856964`,
qui appelle `0078bdb4` une fois). Helpers identifiés par leur code :
`0x7565dc` position `stp s0,s1,[x0,#8]`, `0x7565e4` échelle `[x0,#0x10]`,
`0x7565f4` alpha `[x0,#0x28]`, `0x756608` teinte (r,g,b) `[x0,#0x34]`,
`0x75686c` mode 0..7 `[x0,#0x18]`. Aucun passage d'ombre, aucune seconde image.

## 2. Aucune copie teintée dans tout le binaire

Les seuls appelants de la teinte `00856608` sont `00714820` (fantôme de pose,
sheet 99), `0073c2bc` (`land_lock`) et `0073de04` (anneau de sélection : le même
nœud rendu 8 fois autour de `+0x264`/`+0x268`). Donc l'ombre n'est **jamais**
une copie noircie d'un sprite.

## 3. L'original montre une silhouette grise : c'est une animation

Captures de l'original : trois colombes blanches et, ailleurs, une **silhouette
grise plate** de la même forme, à la même hauteur d'aile (`crop 130x70 @ 440x335`
de `iav_screen_xp.png`, et `crop 140x90 @ 230x290` de `iav_screen.png`).

Source : le constructeur `00712dec` (vtable `01933f40`, surcharges `00713788`
mise à jour, `00713b44` dessin, `00713e40` clé) :

| `param_4` | archive | animation | couche `+0x284` |
|---|---|---|---|
| 0 (oiseau) | `/58` entrée 2 | `(int)(random*3.0)` ∈ 0..2, `+0x2d4` = 3 | 7 |
| **1 (ombre)** | `/58` entrée 2 | **4 fixe** | 7 |

Le gestionnaire `0067672c` tire le type : `fVar5 = random`, et
`1.0 <= fVar5*3.0` → type 0, sinon **type 1** (une fois sur trois), avant de
créer la créature (`00676b04`). `00676b04` puis `00676ce4` placent la créature
dans la même liste (`00497fc8`).

## 4. Implémentation

`birds.rs` : constante `SHADOW_ANIMATION = 4` ; `Sky::update` lit le tirage des
lanternes et, si `3. * roll < 1.`, force l'animation 4 (restée 0..2 sinon).
Test déterministe `one_renewal_in_three_is_the_shadow_creature`.
