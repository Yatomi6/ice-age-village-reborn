# 227 — `v2-ombres-2` : l'ombre est le SECOND rendu du Critter

## Correction

`00713b44` (ELF `0x613b44 → 0x613e34`) fait **deux** rendus : `0x756964`
(= `00856964`, qui appelle `0078bdb4` une fois) est appelé en `0x613d00`
(l'oiseau) puis en `0x613df0` (l'ombre).

| Étape | Adresse | Code |
|---|---|---|
| position oiseau | `0x613bac-0x613bc8` | `0x63c1b0` → `(s0,s1)` ; `0x7565dc(node,s0,s1)` |
| alpha oiseau | `0x613cf0` | `0x7565f4(node,[this+0x2d0])` |
| **rendu 1 = oiseau** | `0x613d00` | `0x756964(node)` |
| garde | `0x613d04` | `if (type > 1) return` |
| teinte de l'ombre | `0x613d10-0x613d28` | `0x756608(node, 0.1372549, 0.0, 0.2196078)` |
| position de l'ombre | `0x613d2c-0x613d64` | `y = node.y + [0x18ac320] × 300.0 × zoom` |
| alpha de l'ombre | `0x613d68-0x613dc4` | `[this+0x244]` : `≥-200` → 100, `≤-400` → 0, sinon `(d+400)×0,5` |
| **rendu 2 = ombre** | `0x613de4-0x613df0` | `0x7565f4(node,alpha)` puis `0x756964(node)` |
| remise à zéro | `0x613df4-0x613e10` | teinte `(1,1,1)`, alpha `255` |

Constantes `.rodata` : `0x15743a8 = 0.137254908`, `0x15743ac = 0.219607845`,
`0x1558658 = 300.0`, `0x157242c = -200.0`, `0x15743b0 = -400.0`,
`0x157111c = 200.0`, `0x1558630 = 100.0`.

## Le facteur `v`, enfin lu

`v = [*(0x1882358) + 0x38]`. La case `0x1882358` se relocalise (`.rela.dyn`,
R_AARCH64_RELATIVE, addend `0x18ac2e8`) vers un objet statique en `.bss` ;
`+0x38` donne donc l'adresse fixe **`0x18ac320`** = `DAT_019ac320`, la constante
« monde » du client, déjà portée par `world_zoom()` (0,7 en boutique, × le zoom
UI). Un écrivain parmi d'autres : `0x3bc398` y pose `0x3f666666` (0,9f).
Le décalage de l'ombre est donc **300 x zoom monde** pixels vers le bas.

## Implémentation

- `birds.rs` : `SHADOW_TINT = [35/255, 0, 56/255]`, `SHADOW_DROP = 300.`,
  `shadow_alpha(world)` = la rampe −400/-200 → 0..100 ; test
  `shadow_alpha_follows_the_drift_thresholds`.
- `village.rs` : pour chaque oiseau, un second `Item` (même atlas, même
  animation, même âge, même échelle) descendu de `300 × zoom`, composé et
  peint avant les autres avec la teinte sombre.
