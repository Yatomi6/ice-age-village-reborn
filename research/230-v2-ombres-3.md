# 230 — `v2-ombres-3` : l'ombre existait mais passait sous le sol

Le lot -2 composait l'ombre dans une **passe séparée peinte avant** `items`
(terrain, parcelles, eau) : le sol la recouvrait, d'où « je n'ai pas vu les
ombres ». `village.rs` peint maintenant `Pass::World` puis `Pass::Shadows`
(`PAINT_ORDER`), ce qui rend l'ombre visible après le terrain, teintée
`(35, 0, 56)` en **multiplicatif** (`Color::new(tint…, alpha)`, déjà en place).

Alpha de vol : `Bird::advance` arrête l'oiseau à `dy = −170`, au-dessus du seuil
`−200` de `00713b44` → `shadow_alpha()` vaut **100/255 constant** ; la rampe
`(d+400)×0,5` (seuils −200/−400) ne s'active qu'au-delà de l'enveloppe de vol.
