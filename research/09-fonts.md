# Polices bitmap (atlas de glyphes)

Découverte : les polices de l'original ne sont **pas** des TTF. Ce sont des atlas
BSPRITE (variante BMP, `flags = 0x28090d39`) dont chaque module `Image` est un glyphe.

## Détection

`cargo run --release -p reborn-formats --example glyph_scan -- ~/iav-extracted`

Atlas identifiés (modules ≤ 48×48, ≥ 60 % de petits modules) :

| Blob | Modules (petits/total) | Taille atlas | Rôle probable |
|------|------------------------|--------------|---------------|
| `1_000` … `1_009` | ~230 / 238 | 1024×~100, 170×143 | Latin + symboles + cyrillique (base) |
| `3_000/002/003/007` | ~1200 / 1225 | 2048×~384…1222 | grand jeu (unicode) |
| `5_*`, `7_*`, `9_*` | ~2600 / 2653 | 2048×~1000 | CJK (vérifié visuellement : `5.pak_000` = idéogrammes) |
| `11_000/002/003` | ~285 / 289 | 2048×~60 | autre script |
| `13_003` | 161 / 162 | 2047×96 | petit jeu |

Chaque blob = un poids/taille de police (plusieurs variantes par famille).

## Reste à faire

- Ordre établi : voir `research/25-glyph-mapping.md` (tri par point de code des caractères
  uniques du `.LANG`, avec corrections ; ASCII `frame = cp - 30` confirmé pour `1_000`).
- Identifier familles/tailles (le HUD du jeu utilise des tailles ~12/16/24 px).
- Vérifier qu'aucun rendu n'utilise `roboto_medium_numbers.ttf` (seule TTF de l'APK).
