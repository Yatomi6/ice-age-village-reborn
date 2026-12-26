# 25 — Mapping glyphe → point de code Unicode

## Méthode reproductible

Outil : `python3 tools/glyph_mapping.py --cache ~/iav-cache --out ~/iav-cache/fonts/glyph-map.json`
(stdlib uniquement, cache local en lecture seule ; la table produite reste hors Git).

1. Lecture des `.LANG` (`22.pak_000..015.bin`, big-endian `u16 id_len / id / u16 text_len / text / u32 section`).
2. Pour les atlas 3, 5, 7, 9, 11, 13 : les frames suivent les **caractères uniques triés par point de code**
   du `.LANG` de la langue concernée, à quelques exceptions près (markup `[ ] |`, espaces insécables,
   caractères ajoutés/retirés entre la génération de police et la version courante du `.LANG`).
   Les corrections d'alignement sont consignées dans `tools/glyph_corrections.json`.
3. Pour `1_000` (latin/cyrillique) : `frame = codepoint - 30` est vérifié pour ASCII imprimable
   (frames 2..96 = U+0020..U+007E) et les frames 204..269 suivent l'alphabet cyrillique russe
   (majuscules puis minuscules, `Ё`/`ё` inclus).

### Découverte BSPRITE importante (grands atlas de glyphes)

Dans les atlas 3, 5, 7, 9 (plus de 1024 modules), le champ `module` des FModules ne code que
10 bits utiles (`module u8` + 2 bits dans `flags`, soit un index modulo 1024) et se répète tous
les 1024 glyphs. L'ordre des modules de l'atlas est en réalité aligné sur l'ordre des frames :
la frame `i >= 2` utilise le module `i - 1` (vérifié visuellement et par correspondance OCR sur
9.pak : frames 116+ = 一, 丁, 七, 三, 上… et frames 1281 = module 1280 cohérent avec la liste
triée). `crates/reborn-formats/src/bsprite.rs` reste à adapter pour ce cas ; les outils Python
appliquent cette règle pour les atlas dont `len(modules) + 1 == len(frames)`.

## Résultats par atlas

| Atlas | Langue / source | Frames | Mappés | Non résolus | Confiance |
|---|---|---|---|---|---|
| `1_000` | latin/cyrillique (multi-langues) | 312 | 161 | 151 | ASCII et cyrillique : élevée (vérifié sur frames/modules) ; accents latin étendus (frames 98..203) et symboles/ligatures (270..311) non résolus |
| `3_000` | coréen (`22.pak_006.bin`) | 1226 | 1224 | 2 | élevée (alignement trié, 8 skips markup/anciens, 0 extra) |
| `5.pak_000` | japonais (`22.pak_005.bin`) | 2608 | 2507 | 101 | bonne (kanji triés ; 99 frames extra hors `.LANG` courant non résolues, 112 skips) |
| `7.pak_000` | chinois simplifié (`22.pak_007.bin`) | 2606 | 2532 | 74 | bonne (72 frames extra non résolues, 110 skips) |
| `9.pak_000` | chinois traditionnel (`22.pak_015.bin`) | 2654 | 2616 | 38 | bonne (36 frames extra non résolues, 40 skips) |
| `11_000` | japonais kana + symboles (`22.pak_005.bin`, filtre hors CJK) | 290 | 283 | 7 | moyenne (5 frames extra, 13 skips, kana au style bitmap difficile à recouper automatiquement) |
| `13_000` | thaï (`22.pak_012.bin`) | 165 | 163 | 2 | élevée (5 skips markup/ancien, 0 extra) |

Les frames 0 et 1 de chaque atlas restent non résolues (emplacements réservés / saut de ligne).

## Vérification sur textes réels

- `13_000` : tous les caractères utiles du thaï de `22.pak_012.bin` sont couverts sauf `[ ] | NBSP 捆`
  (marqueurs/ancien contenu) ; contrôle par similarité de glyphes (kana/thaï) et par comptage exact.
- `3_000` : couverture du coréen `22.pak_006.bin` à 1224/1226 frames ; skips = `= [ ] NBSP 넷 빅 앤 쿵`
  (marqueurs et 4 caractères absents de la police).
- `5/7/9` : l'alignement trié suit les textes réels ; les frames en trop correspondent à des
  glyphes d'anciennes versions ou à des caractères hors `.LANG` courant, listés dans
  `unresolved_frames` de la sortie JSON. Les caractères manquants (skips) sont listés dans
  `tools/glyph_corrections.json`.
- `11_000` : base ASCII + kana/punctuation ; 5 frames extra et 8 kana douteux à revoir
  (probable confusion entre kana voisins lors du contrôle automatique).
- `1_000` : rendu latin/ASCII et cyrillique exploitable ; les accents précomposés restent à
  raccorder via la décomposition modules (accents 97..102, 224, 234) déjà identifiée.

## Cas non résolus (à reprendre)

1. Frames extra des atlas CJK (`5.pak_000`, `7.pak_000`, `9.pak_000`) : identifier le point de code
   par comparaison à une police de référence (les intervalles de points de code sont connus, ex.
   frame 150 de `9.pak_000` entre U+4E95 et U+4E9B).
2. `1_000` frames 98..203 (accents latin étendus) et 270..311 (symboles/ligatures).
3. `11_000` : confirmer les 8 skips de kana et les 5 frames extra.
4. Adapter `reborn-formats::bsprite` pour l'index de module des grands atlas (>1024 modules).
