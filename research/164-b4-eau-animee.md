# 164 — B4 quater : l'eau de la boutique est l'animation 2 de `/58` entrée 6

Suite de [152](152-b4-fond-zoom-3.md), [147](147-b4-fond-zoom-2.md),
[140](140-b4-fond-image.md) et [133](133-b4-fond-boutique.md). Provenance :
`libiceage.so` ARM64 de l'APK (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`,
adresses Ghidra = vaddr ELF + `0x100000`, `llvm-objdump`), le dump
`~/tmp/reborn-exports/all.txt`, et la planche du cache local
`58.pak_006.bin` (`/var/tmp/reborn-p55.qVWSpREh/blobs/`). **Aucune capture** :
le propriétaire juge l'écran.

Le lot 152 laissait le fond de P19 peint avec l'image **32** de la planche de
l'eau. C'est bien l'image que le binaire dimensionne, mais ce n'est que la
**première image d'une animation** : le client en peignait une image fixe.

## 1. La planche `/58` entrée 6 porte huit animations

En-tête lu dans `58.pak_006.bin` (sprite 606, `006e17c8("/58", 6)`) :

| Section | Nombre | Note |
|---|---|---|
| modules | 37 | sous-rectangles 168 × 42 de l'atlas 1024 × 512 |
| fmodules | 3 222 | 2 par image pour les images 32 à 47 : `(0, 0)` et `(0, 42)` |
| frames | 68 | images 0 à 67 |
| aframes | 68 | `frame` = index, `time` 3, offsets nuls |
| anims | 8 | 16, 16, 16, 16, 1, 1, 1, 1 aframes |

Détail des animations (`first_aframe`, `aframe_count`) :

| Anim | aframes | Frames | `time` | Offsets |
|---|---|---|---|---|
| 0 | 0 → 15 | 0 → 15 | 3 | `(−56, −38)` |
| 1 | 16 → 31 | 16 → 31 | 3 | `(152, −108)` |
| **2** | **32 → 47** | **32 → 47** | **3** | **`(0, 0)`** |
| 3 | 48 → 63 | 48 → 63 | 3 | `(0, 0)` |
| 4 à 7 | 64, 65, 66, 67 | idem | 1 | `(0, 0)` |

Les seize images de l'animation 2 ont exactement la même géométrie : deux
fmodules `(0, 0)` et `(0, 42)` de modules 168 × 42. Seul le contenu change :
le pavage ne bouge pas, l'eau ondule sur place. `frame` 32 de l'anim 2 est
l'image que `0052b70c` dimensionne (`0x20`).

## 2. Par quel champ `0052b70c` choisit l'image 32

`0052b70c` ne choisit **pas** l'image de dessin : il lit seulement sa taille.
`fVar3 = 0078b830(feuille, 0x20)` et `fVar4 = 0078b868(feuille, 0x20)` sont la
largeur et la hauteur du **fmodule** de l'image 32 (168 × 42, × le facteur
`+0x254` = 2,0) ; c'est le **pas** de la boucle. Le dessin, lui, passe par un
lecteur `GLLibPlayer` (`UI+0x1d80`) créé à l'ouverture de P19 :

```
004c8b64 (ouverture de P19)
  pvVar10 = operator_new(0x38)
  00856494(pvVar10, &sheet("/58", 6), 0, 0)   // lecteur + feuille /58 entrée 6
  *(UI + 0x1d80) = pvVar10
  0085664c(*(UI+0x1d80), 2, 0xffffffff, 0)   // asm 0x3c8cd8 : w1 = 2, w2 = −1, w3 = 0
```

`0085664c(lecteur, anim, boucles, force)` écrit l'**index d'animation** en
`+0x1c` (`2`), remet le compteur d'aframe `+0x20` à
`0` (`00856824` = `0078b62c(feuille, 0x1c)` = 16, reste modulo 16), l'écoulé
`+0x24` à 0, la boucle `+0x2c` à `0xffffffff − 1 = 0xfffffffe` (négatif = sans
fin, `008569e8` : `iVar1 < 1` remet l'aframe à 0) et `+0x35` à 0.

Le dessin par `0052b70c` (`00856964`) envoie à `0078bdb4` les champs du lecteur :

| Champ | Rôle |
|---|---|
| `+0x08`, `+0x0c` | position (posée par `008565dc`, coin de la tuile) |
| `+0x10`, `+0x14` | échelle (posée par `008565e4`) |
| `+0x1c` | **index d'animation** (2) |
| `+0x20` | **index d'aframe dans l'animation** (0 → 15) |
| `+0x24` | écoulé depuis l'image courante (ms) |
| `+0x28` | 0xff (couleur) |
| `+0x2c` | tours restants (`0xfffffffe` = infini) |
| `+0x30` | **millisecondes par unité de `time`** = 33 |
| `+0x34`, `+0x35` | fanion de fin |

L'image peinte est donc `aframe[first_aframe(2) + (+0x20)].frame` = `32 + k` :
la frame 32 n'est que `k = 0`.

## 3. Le rythme : 33 ms par unité, pas 40

`00856494` charge aux offsets `+0x24..+0x30` le quadword constant de
`0x157d230` : `{0, 0xff, 1, 0x21}` (`ldr q2, [x9, #0x230]` puis
`stur q2, [x19, #0x24]` en asm `0x756504`). Donc **`+0x30 = 0x21 = 33`** ms par
unité de `time`.

La durée d'une aframe est (`008568e8`) `param_1[6] × 0078b60c(feuille, anim,
aframe)` = `33 × time`. Pour l'animation 2, `time = 3` sur les seize aframes :

| Grandeur | Valeur |
|---|---|
| durée d'une image | `3 × 33` = **99 ms** |
| un tour | `16 × 99` = **1 584 ms** |
| images | 32 → 47, puis retour à 32 (boucle infinie) |

L'avancement se fait dans `008569e8(lecteur, delta_ms)` (`delta_ms = *(int *)
(UI+0xcc0)`), appelé par `0052e4cc` (dump l. 283024 et 283039) quand
`*(ushort *)(UI+0xacc) & 0xff` est non nul et que `00496fc4() & 1 == 0` :
`+0x24 += delta`, puis tant que `+0x24 >= durée`, `+0x24 -= durée` et
`+0x20 = (+0x20 + 1) modulo 16`. L'horloge part de zéro à l'ouverture de P19 :
elle n'est pas celle du passage.

**`00553e64` n'entre pas dans ce chemin.** Le `0x28` = 40 ms de `00553e64` est
le multiplicateur de `time` des **fiches** de panneau (`psVar10[0xd]`,
`psVar10[6]` = aframe, `psVar10[7]` = animation) ; ses seize champs sont lus dans
les listes `UI+0x1190` / `UI+0x11b0` (fiches de couche), où le fond n'est pas :
il vit dans le lecteur `UI+0x1d80`. Le `word[7]` non nul d'une fiche y déclenche
`005540c4` (logique de jeu, 37 644 octets), pas la planche de l'eau.

## 4. Le ciel : c'est le fond d'effacement, aucun sprite

`0052adb0` bras boutique, dans l'ordre exact :

| Étape | Source |
|---|---|
| `0073f004(0, 0, w, h)` : `glScissor` plein écran | avant tout dessin du monde |
| `if (UI+0x1202e)` : `00740224(0, 0, w, h, 0)` (rectangle noir) | fanion de geste tactile (`0072a90c`/`0072a95c`), remis à 0 juste après ; **0** en boutique |
| `if (DAT_019ac29a)` : `00740224(0, 0, w, h, 0xfff8ead9)` (crème) | `DAT_019ac29a` = 1 seulement quand les données viennent d'un OBB (`0052fbe8`) ; `DAT_01986044 = 1` (assets dans l'APK) → **0** |
| `0073f140(0)` : `glDisable(GL_BLEND)` | préambule du monde |
| `0052b70c(...)` : le fond d'eau | seul dessin du bras boutique |

Aucun sprite de ciel ou de dégradé n'est peint avant l'eau : la recherche des
noms « sky », « ciel », « gradient » dans les tables `21_0xx` et les panneaux
du cache reste vide, et le bras boutique de `0052adb0` n'appelle que `0052b70c`.
Le ciel est **le `glClear` de `0073f208`**, `glClearColor(0x3e24a4a5,
0x3f2dadae, 1.0, 1.0)` = RVB (41, 173, 255), appelé une fois en tête d'image
(un seul appelant, `00495fd0`). La bande `y < 327` que laisse le coin projeté
de `0052b70c` est donc ce bleu ciel, et rien d'autre.

P19 (`36_002` frame 0, 924 × 555 à `(14, 57)`) ne porte pas de ciel non plus :
il couvre `y` 57 → 612 et laisse voir le bleu ciel dans la marge haute
(`0 → 57`) et les marges gauche/droite (14 px).

## 5. Correctif client

`crates/reborn-app/src/loading/village.rs` :

- `SHOP_BACKDROP_ANIM = 2` (`0085664c(…, 2, 0xffffffff, 0)`, asm `0x3c8cd8`) ;
- `SHOP_BACKDROP_UNIT_MS = 0x21 = 33` (quadword constant `0x157d230`) ;
- `shop_backdrop_frame(header, ms)` reproduit `008569e8` : tour de
  `16 × 99 = 1 584` ms, image `aframe_index(aframes[first_aframe + k])` ;
- l'horloge part de l'ouverture de P19 (`shop_opened`, remise à `None` hors
  `Stage::Market`) : `004c8b64` remet l'horloge du lecteur à zéro ;
- les tuiles peignent `frame` au lieu de l'image fixe 32 ; le pas, l'échelle et
  le cadrage de 152 sont inchangés.

Tests déterministes (`cargo test --locked -p reborn-app the_shop`) :

- `the_shop_water_animation_runs_sixteen_frames_at_99_ms` : planche reconstruite
  (8 animations, `time` 3), la première image est 32, chaque image tient
  exactement 99 ms, le tour complet affiche 32 → 47 dans l'ordre, 1 584 ms plus
  tard on revient à 32, aucune image hors planche, offsets d'aframe nuls.

## 6. Ce que le propriétaire doit voir

Canevas 960 × 640 (fenêtre 955 × 522 → 1170 × 640) :

| Zone | Contenu |
|---|---|
| `y` 0 → 327 | bleu ciel uni RVB (41, 173, 255) — aucun sprite |
| `y` 327 → 640 | eau **animée** : image 32 → 47 de `/58` entrée 6, **99 ms par image**, boucle de 1 584 ms (≈ 0,63 tour par seconde) |
| `y` 57 → 612, `x` 14 → 938 | P19 (`36_002` frame 0) par-dessus |

L'animation est visible dans les 14 px de marge gauche/droite (de `y` 327 à
612) et dans la bande du bas (`y` 612 → 640) : les vagues changent de dessin
toutes les 99 ms environ, sans déplacement du pavage.

## 7. Limites

- Pas de capture : le rendu à l'écran reste à juger par le propriétaire.
- Les animations 0, 1 et 3 de `/58` entrée 6 ne sont pas utilisées par le bras
  boutique (aucun appelant ne pose `0085664c(…, 0|1|3, …)` sur `UI+0x1d80`).
