# Relais · lot `h3-habitat-deplacement`

## État

Investigation seule. **Aucun changement de code** : le budget d'appels d'outils a
été consommé par la lecture des sources Ghidra avant la mise en œuvre.

## Établi (voir [242](../../research/242-h3-habitat-deplacement.md))

- Le geste est un **panoramique de caméra** (`0052ef18` ← `006e4084`), pas un
  glisser de l'habitat.
- **Le binaire ne restreint aucune case** : ni `004d68c0`, ni `00498d84`, ni
  `004da8c4`, ni `0065d4f0` ne comparent la case à une case imposée.
- La restriction est **la nôtre** : `crates/reborn-app/src/loading/village.rs:1075`
  calcule `first_habitat_anchor(GRID.cell(CENTER))` une seule fois au
  chargement ; `update_camera` ne rejoue jamais l'ancrage, donc la proposition
  reste figée sur `(8, 3)`.

## Prochaine étape (une seule)

1. Prouver que `004d1da8` → `004d5a1c` est appelé à chaque image (sinon le
   binaire restreindrait lui aussi la proposition → ce serait un `UNKNOWNS`).
2. Dans `village.rs`, re-dériver l'ancre depuis `GRID.cell(centre_écran)` à chaque
   image, et accepter la pose sur la case obtenue.
3. Test déterministe : pose possible sur une case autre que `(8, 3)`.
