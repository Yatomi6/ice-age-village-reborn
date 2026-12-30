# 165 — B4 quinquies : la composition du fond de la boutique P19

Reprise du lot `b4-eau-animee-2` (aucun commit). Suite de
[164](164-b4-eau-animee.md), [152](152-b4-fond-zoom-3.md),
[147](147-b4-fond-zoom-2.md), [140](140-b4-fond-image.md) et
[133](133-b4-fond-boutique.md).

Retour du propriétaire (essai du 30 décembre, après `22b3d8e`) :

> « fais b4 eau animée, ce n'est toujours pas bon pour le visuel »

L'animation tourne. Le litige est **la composition du fond** : ce qui est
peint, où, à quelle échelle, en combien de tuiles, et ce qui reste de ciel.

## 0. Constat de départ (code livré au 164)

| Élément | Valeur | Provenance |
|---|---|---|
| `SHOP_BACKDROP_SPRITE` | `606` | `006e17c8("/58", 6)` |
| `SHOP_BACKDROP_ANIM` | `2` | `0085664c(lecteur, 2, 0xffffffff, 0)` |
| `SHOP_BACKDROP_UNIT_MS` | `33` | quadword `0x157d230` |
| `SHOP_BACKDROP_TILE` | `[168, 42]` | `0078b830` / `0078b868` sur `0x20` |
| `SHOP_BACKDROP_METRIC` | `2.` | `+0x254` de la feuille |
| pas du pavage | `[168, 42] × zoom × 2` = `235,2 × 58,8` à `zoom = 0,7` | idem |
| `SHOP_CENTER` | `[-159, -370]` | `00552ddc(UI, 1)` |
| coins | `GRID.project([[-48, 18], [105, 18]])` + 3 cases | `shop_backdrop_corners` |
| ciel | `clear_background(SKY)` RVB (41, 173, 255) | `0052adb0` / `0073f208` |

Conséquence mesurable : P19 occupe **924 × 555 à (14, 57)** sur 960 × 600 →
l'eau n'est visible que dans **14 px** de marge gauche/droite et dans la bande
du bas.

---

*(sections suivantes : capture, mesure, binaire, correctif)*
