# Polices bitmap (atlas de glyphes)

Découverte : les polices de l'original ne sont **pas** des TTF. Ce sont des atlas
BSPRITE (variante BMP, `flags = 0x28090d39`) dont chaque module `Image` est un glyphe.

## Détection

`cargo run --release -p reborn-formats --example glyph_scan -- ~/iav-extracted`

Atlas identifiés (modules ≤ 48×48, ≥ 60 % de petits modules) :

| Blob | Modules (petits/total) | Taille atlas | Rôle probable |
|------|------------------------|--------------|---------------|
| `1_000` … `1_009` | ~230 / 238 | 1024×~100, 170×143 | Latin + symboles + cyrillique (base) |
| `3_000/002/003/007` | ~1200 / 1225 | 2048×~384…1222 | coréen |
| `5_*`, `7_*`, `9_*` | ~2600 / 2653 | 2048×~1000 | chinois simplifié (5), japonais avec kana (7), chinois traditionnel (9) |
| `11_000/002/003` | ~285 / 289 | 2048×~60 | arabe et formes de présentation |
| `13_003` | 161 / 162 | 2047×96 | thaï |

Chaque blob = un poids/taille de police (plusieurs variantes par famille).

## Correspondances vérifiées

Sur les variantes `_000`, le [mapping Unicode](25-glyph-mapping.md) couvre
9 813 frames sur 9 861. Les kana sont dans le 7. Les frames finales du 11
contiennent notamment les ligatures arabes lam-alef. Le rendu BSPRITE rétablit
les indices cycliques des images des polices séquentielles. Les lettres
accentuées du 1 peuvent combiner plusieurs modules.

## Reste à faire

- Comparer les autres tailles avant de leur appliquer les indices des variantes `_000`.
- Identifier familles/tailles (le HUD du jeu utilise des tailles ~12/16/24 px).
- Vérifier qu'aucun rendu n'utilise `roboto_medium_numbers.ttf` (seule TTF de l'APK).
