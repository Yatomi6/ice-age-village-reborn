# 05 — Format BSPRITE v5 (Ice Age Village)

Décodé le 2026-12-26, implémenté dans `crates/reborn-formats/src/bsprite.rs`.
Vérifié sur les **207 blobs BSPRITE** extraits de l'APK (`~/iav-extracted`) : 207/207 parsés.

Sources externes (documentation communautaire du conteneur AuroraGT BSprite v5) :
- `SmithGoll/dia_data` → `bsprite/bsprite_v5.txt`, `programs/test/get_bs_flag_v5.c`
- `palaceswitcher/Gameloft-J2ME-Tools` (issue #8)

## Structure observée dans Ice Age Village

Tous les fichiers IAV ont exactement les mêmes drapeaux : `flags = 0x284D8D31`
(`BS_MODULES | BS_MODULES_WH_SHORT | BS_MODULES_XY_SHORT | BS_FRAMES |
BS_FM_OFF_SHORT | BS_NFM_SHORT | BS_FRAME_RECTS | BS_ANIMS | BS_AF_OFF_SHORT |
BS_NAF_SHORT | BS_EXTRA_FLAGS | BS_TRANSP_FIRST | BS_SINGLE_IMAGE`).

Les champs sont **little-endian**.

```
u16  magie = 0x05DF        (octets « DF 05 »)
u32  flags = 0x284D8D31
u32  0x00000200            (constante, offsets 6..10)
--- Modules ---
u16  nm
nm × module :
  u8 tag
    0x00  Image      : i16 x, i16 y, u16 w, u16 h   (sous-rect de l'atlas)
    0xFE  FillRect   : u32 couleur, u16 w, u16 h
    0xFF  Rect       : u32 couleur, u16 w, u16 h
    0xFD  Marker     : u16 w, u16 h
    0xF9/0xFA Triangle : u32 couleur, 4×i16 points
    0xF7  FiveBytes  : 13 octets (rare : 26_002 uniquement)
--- Frames ---
u16  tnfm
tnfm × FModule (6 octets) : u8 module, i16 x, i16 y, u8 flags
u16  tnfrc
tnfrc × Rect (8 octets) : i16 x, i16 y, u16 w, u16 h
u16  nf
nf × Frame (5 octets) : u16 nb_fmodules, u16 premier_fmodule, u8 nb_rects
nf × bornes (8 octets) : i16 x, i16 y, u16 w, u16 h
--- Animations ---
u16  tnaf
tnaf × AFrame (7 octets) : u8 frame, u8 durée, i16 x, i16 y, u8 flags
u16  na
na × Anim (4 octets) : u16 nb_aframes, u16 premier_aframe
--- Queue fixe (14 octets) ---
u8   0x01
u16  width
u16  height
u8   0x02
u32  plane_size = width * height / 2
u32  méta (4 octets : p. ex. f8 f8 f8 02, 78 78 78 26 — couleur/transparence à confirmer)
--- Pixels ---
[plan couleur ETC1 : plane_size octets][plan alpha ETC1 : plane_size octets]
```

- Un **module Image** `(x, y, w, h)` est le rectangle de l'atlas décodé (PNG).
- Un **FModule** place un module avec un décalage `(x, y)` (négatif = ancrage).
- Une **Frame** référence une plage de FModules + un rectangle de bornes.
- Un **AFrame** référence une frame + une durée (ticks) + un décalage.
- Une **Anim** référence une plage d'AFrames (séquences de frames).

### Points encore à confirmer

- **FModule avec `module = 255` et `flags = 0xC0` (ou `0xC1`)** : beaucoup de
  frames n'utilisent que ce type d'entrée (p. ex. `48_004`, `24_001`). Piste :
  « HyperFrame » (référence à une autre frame) ou module masqué. À élucider
  pour le rendu fidèle des animations concernées.
- **AFrame avec `frame = 255`** : sentinelle analogue (observée dans `26_001`).
- **Signification des flags de FModule/AFrame** (flip X/Y, rotation, extension
  d'index sur 2 bits : la doc v5 dit « bits 4..7 = extension de l'index »).
- **4 octets de méta de la queue** (souvent `f8 f8 f8 02`).
- **`40.pak_000.bin`** : très gros en-tête (2,1 Mio) — zone de pixels inférée à
  revoir.
- **3 stubs de 66 octets** (`30_002`, `40.pak_002`, `60_011`) : pas de queue
  image, dimensions 4×4.

## Outils

- `crates/reborn-formats` : `parse_bsprite_header`, `decode_bsprite`, exemple
  `bsprite_scan <dir>`, `dump_bsprite <in> <out.rgba> info`.
- `tools/bsprite_extract.py` : extraction legacy Python (78 PNG + manifeste).


## Variante « BMP single image » (flags sans `BS_EXTRA_FLAGS`)

Certains atlas (grandes banques : `11_*`, `13_*`, `17_000`, `19_*`, `43..68`)
utilisent la **même** en-tête v5 mais un autre jeu de flags :

- `0x28090d39` (avec `BS_MODULE_IMAGES_TC_BMP` bit 3 + `BS_SINGLE_IMAGE` bit 29,
  sans `BS_EXTRA_FLAGS` bit 22 → pas de `u32` supplémentaire après les flags,
  contrairement aux atlas ETC1 `0x284d8d31`).
- Après la section animations : `u16 pixel_format`, `u16 data_format`,
  `u8 ni`, `u16 width`, `u16 height`, puis les pixels bruts :
  - `0x4444` → **ARGB4444** LE, 2 octets/pixel ;
  - `0x8888` → **ARGB8888**, 4 octets/pixel (octets A,R,G,B).
- Les modules `Image` référencent des rectangles dans cette image unique.
- Exemples : `13_000` = 2048×29 (164 modules), `17_000` = 1020×1212 (18 modules,
  58 frames), `11_000` = 247 Ko.

`parse_bsprite_header` / `decode_bsprite` gèrent désormais les deux variantes
(149 atlas décodés au total au lieu de 78).
