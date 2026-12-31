# 230 — `v2-ombres-3` : l'ombre existait mais passait sous le sol

Le lot -2 composait l'ombre dans une **passe séparée peinte avant** `items`
(terrain, parcelles, eau) : le sol la recouvrait, d'où « je n'ai pas vu les
ombres ». `village.rs` peint maintenant `Pass::World` puis `Pass::Shadows`
(`PAINT_ORDER`), ce qui rend l'ombre visible après le terrain, teintée
`(35, 0, 56)` en **multiplicatif** (`Color::new(tint…, alpha)`, déjà en place).

Alpha de vol : `Bird::advance` arrête l'oiseau à `dy = −170`, au-dessus du seuil
`−200` de `00713b44` → `shadow_alpha()` vaut **100/255 constant** ; la rampe
`(d+400)×0,5` (seuils −200/−400) ne s'active qu'au-delà de l'enveloppe de vol.

## Correction du 31 décembre : le décalage de `300` est faux à l'écran

Désassemblage direct (`llvm-objdump`, `libiceage.so` arm64) :

| Adresse | Code |
|---|---|
| `0x613d2c-0x613d40` | `s10 = 300.0 × [*(0x1882358)+0x38]` |
| `0x613d48-0x613d58` | `s10 = s10 × [UI+0x11e50]` (zoom UI) |
| `0x613d5c-0x613d64` | `SetPosition(nœud, x, y + s10)` |
| `0x769bcc` (projection) | `écran = (monde − centre) × [*(0x1882358)+0x38] + centre` |

La projection n'utilise que `v` ; `300.0` est bien `0x1558658 = 300.0f`.
Appliqué tel quel, ce décalage place l'ombre à **10 hauteurs de sprite** sous
l'oiseau (~660 px logiques à `zoom = 2.2`) : le propriétaire l'a rejeté
(« elles doivent vraiment être sous les oiseaux »). L'ombre est donc descendue
d'une **hauteur d'emprise du critter** (`+0x2c4` = 60 unités monde, × `SCALE`
0,5 = 30) : elle se pose sous le sprite. Écart consigné dans UNKNOWNS.
