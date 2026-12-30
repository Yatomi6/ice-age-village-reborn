# Relais `pastille-position-4` — la hauteur `h` de l'étiquette vaut −44

Consigne : [`docs/prompts/relais-pastille-position-4.md`](../prompts/relais-pastille-position-4.md).
Note de recherche : [`research/160-pastille-position-4.md`](../../research/160-pastille-position-4.md).
Lot précédent : [`relais-pastille-position-3.md`](relais-pastille-position-3.md)
(`h = −22`, fusionné). Aucune vérification visuelle (consigne) : le propriétaire
juge l'écran.

Retour du propriétaire (essai du 30 décembre, après le lot 154) : « **c'est
toujours trop bas.** »

## 1. Cause : le créneau de `m_dernière` n'est pas `k = 0` mais `k = 1`

`0070bdd0` écrit `[objet+0x350]` = `min(rect.y, m_dernière + m_0,
m_dernière + m_1)`. `m_dernière = 0078b8e8(font, glyphe, (1 < lignes))`, où
`lignes = 0078b638(font, glyphe)` lit l'octet `font+0x98[glyphe]` — rempli par
`0078a11c` avec le **premier octet de chaque enregistrement d'index**
`[u8 lignes, u16 base]`.

Décodage de `blobs/1_000.bin` (la police de l'étiquette : `def+0xb8` famille,
`def+0x12c` = 100 → créneau 0) : section des métriques (`00789b74`) à l'octet
**2146** (763 × 6 o.), section d'index (`0078a11c`) à l'octet **6726**
(312 × `[u8 lignes, u16 base]`). Les enregistrements portent `lignes = 2`
(3 pour le premier glyphe), donc `1 < 2` est vrai → `m_dernière = y(k = 1)`.

| métrique | valeur |
|---|---|
| `y(k = 0)` (311 / 312 glyphes) | `0` |
| `y(k = 1)` (175 / 312 glyphes) | `−22` |
| `h = min(rect.y, −22 + 0, −22 + (−22))` | **−44** |

Le lot 154 lisait `lignes = 1` → `k = 0` → `m_dernière = 0` → `−22`. Il manquait
la seconde hauteur de ligne.

## 2. Chiffré : attendu / obtenu

Pivot de test `[320, 480]` (échelle 1), aframe `(0, −34)` inchangée :

| | lot 154 obtenu | attendu (ce lot) |
|---|---|---|
| point de la pastille | `[320, 424]` | `[320, 402]` |
| bulle 60 × 61 (origine) | `[291, 394]` | `[291, 372]` |
| pièce 39 × 38 (origine) | `[302, 405]` | `[302, 383]` |
| point en boutique (`× 0,7`) | `[320, 430,6]` | `[320, 415,2]` |
| point à zoom caméra 2,2 | `[320, 397,6]` | `[320, 349,2]` |

Écart : **22 px** à l'échelle 1, **15,4 px** en boutique, `22 × zoom` en zoom
caméra — vertical seulement (`mov v0.16b, v8.16b` dans `0070d28c`).

## 3. Pistes de la consigne

1. **`h`** : le glyphe exact (`def+0x132` = 4, `def+0x12e + 2` = 2) change
   `m_1` (`−25` ou `+13` selon le glyphe) mais c'est le **créneau** de
   `m_dernière` qui double le terme (`k = 1` au lieu de `k = 0`).
2. **`0070d28c` en désassemblage brut** (ELF `60d28c`–`60d3fb`) : **un seul
   `fadd`** (`60d350`, `fadd s1, s9, s0`), `mov v0.16b, v8.16b` pour `x`. Aucun
   terme de hauteur de module 221 : la bulle est posée par les offsets de son
   fmodule (`−29, −30`), que `compose` applique déjà.
3. **Ancrage** : rien à ajouter ; l'original et le client dessinent le module
   221 à `(−29, −30)` du point (`research/32`).
4. **Texte du nom** : non dessiné par le client ; sa position est déjà celle de
   `0070c830`.

## 4. Fichiers touchés

- `crates/reborn-app/src/loading/village.rs` : `LABEL_METRIC_Y = -22.`,
  `BADGE_LABEL_HEIGHT = 2. * LABEL_METRIC_Y` (`-44`), doc de `badge_point`
  (relevé du désassemblage brut), test
  `the_label_height_is_the_last_line_plus_the_second_metric`, et
  `the_ready_badge_rises_by_the_label_height_at_the_world_scale` mis à jour
  (`[320, 402]`, 30,8 px en boutique, 96,8 px à zoom 2,2).
- `research/160-pastille-position-4.md`, ce fichier.

**Non modifié** : l'aframe `(0, −34)`, le point de pose (`0073c23c`),
`walkers.rs`, `hud.rs`.

## 5. Commandes lancées

```bash
/usr/bin/llvm-objdump -d --start-address=0x60d28c --stop-address=0x60d420 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so
/usr/bin/llvm-objdump -d --start-address=0x68b8e8 --stop-address=0x68b950 …
python3 tools/cases.py --addr 0x70bdd0 --show --lines 300
python3 tools/cases.py --addr 0x78b638 --show
python3 tools/cases.py --addr 0x78a11c --show --lines 330
# décodage du blob 1_000 (2146 / 6726 / 7976), hors dépôt
cargo test --locked -p reborn-app loading::village
./dev check
```

## 6. Ce qui reste non vérifié

- Aucune comparaison visuelle : le propriétaire juge l'écran.
- Les tables `+0x230` / `+0xf8` / `+0x118` sont vides dans les blobs `1_00x`
  (compteur 0 avant le bloc d'images) : le glyphe emballé de `0078b9a0` n'est
  pas résolu ; `−22` est la valeur modale du créneau `k = 1`.
- La famille de `def+0xd0` (police de `m_0` / `m_1`) n'est pas établie ;
  `h` reste entre −30 et −62 selon la police réelle.
- Le fondu `UI+0xacd` de `0070d28c`.

## 7. Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Quand le décompte de production est à zéro (« Prêt »), la bulle bleue et sa
pièce se posent **78 px au-dessus** du point de pose de l'habitat à l'échelle 1
(34 px d'aframe + 44 px de hauteur d'étiquette), soit **54,6 px** en boutique —
22 px de plus (15,4 px en boutique) que le lot 154. Si la pastille est
maintenant trop haute, c'est que `m_dernière` ne devait pas prendre le créneau
`k = 1` ; si elle est encore trop basse, la police réelle de `def+0xd0` a un
`y(k = 1)` plus négatif (`1_003` : −40). Aucun résultat n'est déclaré validé :
seul le propriétaire tranche.
