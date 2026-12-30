# Relais `pastille-position-3` — la pastille monte de la hauteur de l'étiquette

Consigne : [`docs/prompts/relais-pastille-position-3.md`](../prompts/relais-pastille-position-3.md).
Note de recherche : [`research/154-pastille-position-3.md`](../../research/154-pastille-position-3.md).
Lots précédents : [150](relais-pastille-position-2.md) (`h × DAT × zoom` chiffré,
non appliqué), [149](relais-pastille-position.md) (aframe `−34 px`).
Aucune vérification visuelle (consigne) : le propriétaire juge l'écran.

Retour du propriétaire (essai du 30 décembre) : « **la bulle est toujours trop
basse, peut-être que le point de pose de l'habitat est mal estimé aussi.** »

## 1. Le point de pose : déjà juste, ce n'est pas la cause

`0073c23c` projette `project(x + [+0x288], y + [+0x28c])`, l'empreinte du
modèle (`0073d0ec`, `00714304`) :

| écrivain | `+0x288` (axe `x` du monde) | `+0x28c` (axe `y`) |
|---|---|---|
| `0073d0ec` (bâtiments de carte) | `modèle+0x13c` = notre `height` | `modèle+0x13a` = notre `width` |
| `00714304` (aperçu du panneau) | `modèle+0x13c` | `modèle+0x13a` |
| `0073b304` (acteur, sans modèle) | `1` | `1` |

L'habitat **arrivé** (`00709928`, vtable `01933b30`) passe par
`004bac50 … → 0049814c` puis `0073c23c`. L'aperçu par `004d5a1c` →
`00714304` puis `0073c23c`. `prepare` faisait déjà exactement cette formule
(extraite en `pose_world`) : **rien à corriger**.

Chiffres (échelle 1, `21_001` : `ani_sloth` = 4 × 4) :

- `project(case)` vs `project(case + (1, 1))` : **24 px en `y`**, 0 en `x` —
  c'est l'écart des **acteurs** (empreinte 1 × 1), déjà appliqué par
  `walkers::teleport` ;
- `project(case)` vs `project(case + (4, 4))` : **96 px en `y`** pour
  l'habitat du paresseux (`project(4,7) = [-72, 132]`,
  `project(8,11) = [-72, 228]`) ;
- la pastille (`0070d28c`) et le corps (`0071025c`) appellent le **même**
  `0073c1b0` sur le même objet : aucun écart de pose entre la bulle et son
  habitat.

## 2. Le signe et la valeur de `h`

- **Signe : négatif.** `0070bdd0` prend le **minimum** de trois candidats
  (`rect.y` du glyphe, `m_last + m_0`, `m_last + m_1`), où
  `m_k = 0078b8e8(font, glyphe, k)` lit une métrique **signée**
  (`font+0x210`, indexée par `font+0x1f0`, × `font+0x254`). Une métrique
  négative = au-dessus du pivot. Le même terme sert à `0070ce1c` pour lever le
  texte « +gain » volant (`param_2 + h × DAT × zoom`) : un `h` positif
  l'enfoncerait dans le sol.
- **Valeur : `-22`.** Décodée dans le blob de police ASCII du cache
  (`blobs/1_000.bin`, sections `00789b74` à 2146 et `0078a11c` à 6726) :
  métrique `y` = `0` à `k = 0` et **`-22`** à `k = 1`. Le décodage est
  contrôlé par la table `x` du même enregistrement, qui rend les avances
  connues (`i` 6, `I` 5, `W` 21, `m` 20). Une étiquette d'une ligne donne
  `min(rect.y, 0, -22) = -22`. Les sept autres polices latines du cache
  donnent `-25/-28/-40/-11/-21/-23/-8`.

**Écart chiffré** (pivot de test `[320, 480]`, échelle 1) :

| | point de la pastille | bulle 60 × 61 | pièce 39 × 38 |
|---|---|---|---|
| obtenu (lot 150) | `[320, 446]` | origine `[291, 416]` | `[302, 427]` |
| attendu (ce lot) | `[320, 424]` | origine `[291, 394]` | `[302, 405]` |

Soit **22 px plus haut** à l'échelle 1, **15,4 px** en boutique (`× 0,7`),
`22 × zoom` au zoom caméra : le terme est multiplié par le même produit
`DAT_019ac320 × UI+0x11e50` que la projection.

## 3. Ce que le lot change

`crates/reborn-app/src/loading/village.rs` :

- `pose_world(x, y, width, height)` : la formule de `0073c23c` sortie de
  `prepare`, documentée (coin bas de l'empreinte) ;
- `BADGE_LABEL_HEIGHT = -22.` : `[objet+0x350]` (`0070bdd0`), provenance et
  contrôles dans la doc ;
- `draw` passe `BADGE_LABEL_HEIGHT * zoom` à `badge_point` (`zoom` porte déjà
  `world_zoom` : 0,7 en boutique). **La pastille monte de 22 px** (15,4 en
  boutique).
- Tests : `the_habitat_pose_is_the_footprint_corner` (96 px pour 4 × 4, 24 px
  pour 1 × 1, `project(case)` vs `project(case + (1,1))`),
  `the_ready_badge_rises_by_the_label_height_at_the_world_scale` (échelle 1,
  boutique, zoom 2,2).
- **Les acteurs ne bougent pas** : `walkers.rs` n'est pas modifié ; son point
  `project(case + 1, case + 1)` est celui que vérifie
  `the_habitat_pose_is_the_footprint_corner` (Sid et Manny validés depuis
  `v1-positions`).

## 4. Ce qui reste non vérifié

- Aucune comparaison visuelle : le propriétaire juge l'écran.
- **La police de l'étiquette** : `00665f6c` rend `+0x130` (8 pour `ani_sloth`,
  400 pour les dinosaures) et `006e1f58` charge la police `taille % 100`, soit
  l'indice 8 — dont le blob `1_008` est vide. La correspondance
  indice → blob n'est pas établie : `-22` est la métrique de la police ASCII
  de base `1_000`. Si la police réelle est plus grande (`1_003` : `-40`), la
  pastille devrait monter davantage.
- Le glyphe exact : `0078b9a0` rend un glyphe **emballé** ; la hauteur de ligne
  est la même pour tous les glyphes latins relevés.
- L'étiquette de nom n'est pas dessinée par le client.
- Le fondu `UI+0xacd` de `0070d28c`.

## 5. UNKNOWNS proposées pour l'intégrateur

- **Police de l'étiquette de nom des habitats** : indice de ressource
  `taille % 100` (`006e1f58`) → blob de police. Les métriques sont désormais
  lisibles dans le cache (`blobs/1_00x.bin`, sections `00789b74` / `0078a11c`) :
  la seule inconnue est la correspondance indice → fichier. Elle fixe `h` entre
  `-8` et `-40` px (`-22` retenu, police `1_000`).

## 6. Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Quand le décompte de production est à zéro (« Prêt »), la bulle bleue et sa
pièce apparaissent **56 px au-dessus** du point de pose de l'habitat (34 px
d'aframe + 22 px de hauteur d'étiquette), au lieu de 34 px au lot précédent :
la bulle est **22 px plus haut**. Le point de pose de l'habitat est inchangé
(coin bas de son empreinte). Si elle est maintenant trop haute, c'est que la
police réelle de l'étiquette est plus petite que `1_000` (`-8` pour `1_009`) ;
si elle est encore trop basse, la police réelle est plus grande (`-40` pour
`1_003`). Aucun résultat n'est déclaré validé : seul le propriétaire tranche.
