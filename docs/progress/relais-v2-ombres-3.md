# Relais · lot `v2-ombres-3` (l'ombre invisible)

**État : cause trouvée et corrigée (ordre de peinture), tests verts.**

## Ce qui a changé

- `village.rs` : `enum Pass { World, Shadows }` + `PAINT_ORDER`. L'ombre est
  peinte **après** le monde (elle était composée et peinte **avant** `items`,
  donc derrière le terrain). Teinte `SHADOW_TINT` toujours multiplicative.
- `birds.rs` : 3 tests — ordre des passes, alpha non nul en vol (100/255 sur
  toute l'enveloppe `dy ∈ [−170, 0]`), teinte `.rodata` `(0.137254908,
  0, 0.219607845)`.
- Le commentaire « dessinée avant le reste » de `village.rs` est corrigé.

## Limites / restes

- L'alpha reste `100/255` en vol : la rampe −200/−400 n'est jamais atteinte
  avec l'enveloppe de vol actuelle ; le champ brut `this+0x244` n'est pas
  mesuré (UNKNOWNS).
- Pas de capture lancée ici : l'essai du propriétaire reste la validation.
