# 230 — `v2-ombres-3` : l'ombre existait mais passait sous le sol

Le lot -2 composait l'ombre dans une **passe séparée peinte avant** `items`
(terrain, parcelles, eau) : le sol la recouvrait, d'où « je n'ai pas vu les
ombres ». `village.rs` peint maintenant `Pass::World` puis `Pass::Shadows`
(`PAINT_ORDER`), ce qui rend l'ombre visible après le terrain, teintée
`(35, 0, 56)` en **multiplicatif** (`Color::new(tint…, alpha)`, déjà en place).

Alpha de vol : `Bird::advance` arrête l'oiseau à `dy = −170`, au-dessus du seuil
`−200` de `00713b44` → `shadow_alpha()` vaut **100/255 constant** ; la rampe
`(d+400)×0,5` (seuils −200/−400) ne s'active qu'au-delà de l'enveloppe de vol.

## Le décalage : `300 × v × [UI+0x11e50]` (31 décembre)

Désassemblage direct (`llvm-objdump`, `libiceage.so` arm64) :

| Adresse | Code |
|---|---|
| `0x613d34-0x613d40` | `s10 = [x21+0x38] × [0x1558658]` = `v × 300.0` |
| `0x613d48-0x613d58` | `s0 = s10 × [UI+0x11e50]` |
| `0x613d5c-0x613d64` | `SetPosition(nœud, x, y + s0)` — `x` inchangé |
| `0x769bcc` (projection) | `écran = (monde − centre) × v + centre` (échelle `v`) |

`0x1558658` = `300.0f` (relu dans le fichier). Les deux facteurs sont distincts :
`v` est l'échelle de **projection** (notre `zoom`), `[UI+0x11e50]` est le facteur
de **scène** que `00713b44` transmet au lecteur (`zoom x UI+0x11e50`, notre
`SCALE` = 0,5 ; `sheet.factor` de 58 vaut 1,0). Le décalage est donc
`300 × zoom × SCALE` = **330 px logiques** au zoom 2,2 du village, soit cinq
hauteurs de sprite — entre les deux essais rejetés par le propriétaire
(1 hauteur « trop proche », `300 × zoom` seul = 660 px « trop loin »).

Reste ouvert : l'alpha, constant `100/255` sur notre enveloppe de vol.
