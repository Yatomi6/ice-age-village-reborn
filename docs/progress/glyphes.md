# F1 — glyphes : note de tâche

## Résultat

- Mapping glyphe → codepoint exporté dans `~/iav-cache/fonts/glyph-map.json` (hors Git) par
  `tools/glyph_mapping.py` (stdlib, cache local en lecture seule).
- Ordre découvert : pour 3/5/7/9/11/13, frames = caractères uniques du `.LANG` triés par point de
  code, moins quelques skips (markup/anciens caractères) et quelques frames extra hors `.LANG`.
- `1_000` : ASCII `frame = cp - 30` (frames 2..96) + bloc cyrillique frames 204..269 mappé.
- Découverte : les atlas >1024 modules ont un index de module BSPRITE tronqué à 10 bits qui se
  répète ; les modules suivent l'ordre des frames (`module = frame - 1`). Documenté dans
  `research/25-glyph-mapping.md` ; `bsprite.rs` reste à corriger pour le cas >1024.
- Corrections d'alignement : `tools/glyph_corrections.json` (codepoints uniquement, pas d'asset).

## Tests exécutés

- `python3 -m unittest discover -s tools -p 'test_infra_glyph_mapping.py' -v` : 4 tests OK.
- `python3 tools/glyph_mapping.py --cache ~/iav-cache --out ~/iav-cache/fonts/glyph-map.json` :
  table produite (1_000: 161/312, 3_000: 1224/1226, 5.pak_000: 2507/2608, 7.pak_000: 2532/2606,
  9.pak_000: 2616/2654, 11_000: 283/290, 13_000: 163/165).

## Limites / suite

- Frames extra `5/7/9/11` non résolues (listées dans `unresolved_frames` du JSON) ; accents latins
  étendus et symboles de `1_000` non résolus ; kana de `11_000` à confirmer.
- `bsprite.rs` : index de module des atlas >1024 modules non géré (workaround dans l'outil Python).
