# 05 — Format BSPRITE v5 (Ice Age Village)

Décodé le 2026-12-26, implémenté dans `crates/reborn-formats/src/bsprite.rs`.
Vérifié sur les **207 blobs BSPRITE** extraits de l'APK (`~/iav-extracted`) : 207/207 parsés.

Sources externes (documentation communautaire du conteneur AuroraGT BSprite v5) :
- `SmithGoll/dia_data` → `bsprite/bsprite_v5.txt`, `programs/test/get_bs_flag_v5.c`
- `palaceswitcher/Gameloft-J2ME-Tools` (issue #8)

## Structure observée dans Ice Age Village

Les fichiers ETC1 étudiés ici ont les drapeaux : `flags = 0x284D8D31`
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
--- En-tête ETC1 à deux plans (10 octets) ---
u8   0x01
u16  width
u16  height
u8   0x02
u32  plane_size = width * height / 2
--- Pixels ---
[plan couleur ETC1 : plane_size octets]
u32  taille du plan alpha en octets
[plan alpha ETC1 : plane_size octets]
```

- Un **module Image** `(x, y, w, h)` est le rectangle de l'atlas décodé (PNG).
- Un **FModule** place un module avec un décalage `(x, y)` (négatif = ancrage).
- Une **Frame** référence une plage de FModules + un rectangle de bornes.
- Un **AFrame** référence une frame + une durée (ticks) + un décalage.
- Une **Anim** référence une plage d'AFrames (séquences de frames).

### Lecture à l’exécution (R1)

Pour les indices sur un octet, les deux bits hauts des flags deviennent
les bits 8 et 9 de l’indice, aussi bien pour AFrame (0x78b9a0) que pour
FModule (0x78b684). Le quartet bas se combine par XOR avec la transformation
parente. Les bits 4 et 5 ne participent à aucun de ces deux calculs.
Les compteurs sur disque occupent deux octets mais le lecteur retient
seulement l’octet bas (0x78a524, 0x78ad74). Voir [32](32-rendu-animations.md)
pour les structures, les durées, les exceptions et le contrôle du cache.

L’octet 255 peut donc désigner une vraie entrée. Dans `48_004` et
`24_001`, le couple (255, 0xc0) donne 1023 pour respectivement 4 et 8
modules locaux. Dans `26_001`, les deux dernières AFrames donnent 255
pour 2 frames. La destination effective de ces références hors plage
reste inconnue (remappage possible). Aucune preuve d’une HyperFrame.
La voie spéciale des polices est décrite dans [25](25-glyph-mapping.md).

### Points encore à confirmer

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

## Correction de l’alignement ETC1 à deux plans

Sur les 78 blobs locaux associés à des métadonnées de format 2 et de taille
de plan égale à largeur × hauteur / 2, le mot little-endian suivant le plan
couleur donne exactement la taille du plan alpha. Le plan alpha termine le
blob dans les 78 cas. Pour `30_003`, le premier plan commence à l’octet 139,
mesure 524288 octets, puis vient la seconde taille à 524427 et l’alpha à 524431.

L’ancien lecteur consommait quatre octets de couleur dans le préfixe et
permutait les deux mots de chaque bloc. Il associait ainsi les sélecteurs
d’un bloc à la base de couleur du suivant. Les deux plans sont en ordre
ETC1 standard. Confiance élevée pour les deux plans. Ne pas extrapoler aux
formats à un seul plan. Pour préserver la compatibilité des fichiers
`meta/`, le préfixe historique de 14 octets peut être conservé par le
lecteur de métadonnées. Le décodeur doit alors reprendre quatre octets
avant sa fin et valider la longueur du second plan.
