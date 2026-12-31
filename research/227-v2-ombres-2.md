# 227 — `v2-ombres-2` : l'ombre est le SECOND rendu du Critter

## Correction du lot précédent

`00713b44` (ELF `0x613b44 → 0x613e34`) fait **deux rendus**, pas un. J'avais
confondu l'appel `0x756964` (= `00856964`, qui appelle `0078bdb4` une fois)
avec un unique appel : il est appelé **deux fois**, `0x613d00` puis `0x613df0`.

## Le dessin, dans l'ordre (tout pour le type ≤ 1, c'est-à-dire les oiseaux)

| Étape | Adresse | Ce que fait le code |
|---|---|---|
| position de l'oiseau | `0x613bac-0x613bc8` | `0x63c1b0` rend la position sol `(s0,s1)` ; `0x7565dc(node, s0, s1)` |
| alpha de l'oiseau | `0x613cf0` | `0x7565f4(node, [this+0x2d0])` |
| **rendu 1 = l'oiseau** | `0x613d00` | `0x756964(node)` |
| garde | `0x613d04` | `if (type > 1) return` |
| teinte de l'ombre | `0x613d10-0x613d28` | `0x756608(node, 0.1372549, 0.0, 0.2196078)` (`[0x15743a8]`, `0.0`, `[0x15743ac]`) |
| position de l'ombre | `0x613d2c-0x613d64` | `x = node.x`, `y = node.y + [global+0x38] × 300.0 × zoom` (`[0x1558658]` = 300.0) |
| alpha de l'ombre | `0x613d68-0x613dc4` | depuis `[this+0x244]` : `≥ -200` → 100 ; `< -400` → 0 ; sinon `((drift+200)/-200 + 1) × 100`, soit `(drift+400)×0.5` |
| **rendu 2 = l'ombre** | `0x613de4-0x613df0` | `0x7565f4(node, alpha)` puis `0x756964(node)` |
| remise à zéro | `0x613df4-0x613e10` | teinte `(1,1,1)`, alpha `255` |

Constantes lues dans le `.rodata` : `0x15743a8 = 0.137254908`, `0x15743ac = 0.219607845`,
`0x1558658 = 300.0`, `0x157242c = -200.0`, `0x15743b0 = -400.0`, `0x157111c = 200.0`,
`0x1558630 = 100.0`.

La teinte : `0x756608(node,r,g,b)` → `0x68e550(objetRendu, r,g,b)` = `str s0,[x0,#0x248]`,
`str s1,[x0,#0x24c]`, `str s2,[x0,#0x250]`, drapeau `[x0,#0x31a]=1` ; `0x68e568` remet
`1.0f` et `0`.

## Ce qui reste inconnu (à ne pas inventer)

Le décalage vertical de l'ombre vaut `v × 300 × zoom` avec `v = [*(0x1882358) + 0x38]`.
La case `0x1882358` se relocalise vers `0x18ac2e8`, en **`.bss`** : la valeur est
posée à l'exécution, illisible dans le fichier. Elle sert aussi d'échelle au
type 2 (`scale = v × zoom × 4.0`). Sans `v`, le décalage exact n'est pas connu.

## Le retrait du lot précédent

La « créature de type 1 » (animation 4) n'est pas l'ombre : elle est tirée à la
place de l'oiseau, pas en plus. Le code a été annulé (`673e301`), pour ne rien
afficher qui ne corresponde pas à l'original.
