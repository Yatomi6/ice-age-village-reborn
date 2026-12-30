# 187 · `sid-marche-dialogue` — d'où vient le « slide sans animation » de Sid

Sources : dump `~/tmp/reborn-exports/all.txt` (décompilations) et
`/tmp/reborn-cam/lib/arm64-v8a/libiceage.so` en assembleur ARM64 (hors dépôt,
`llvm-objdump -d`, base Ghidra = 0x100000 : ELF `0x3e77c0` = `004e77c0`).

## 1. Ce que fait le binaire entre CONTINUE et le dialogue

`004e7784` ne se décompile pas (timeout dans le dump) ; son cas 2 est lu en
assembleur, ELF `0x3e77c0` → `0x3e7870`. Séquence, dans **une seule image** :

| ELF | Ghidra | Effet |
|---|---|---|
| `3e77d0`, `3e77e0` | `006c5240(x, 0/1)` | acteurs 0 (Sid) et 1 (Manny) |
| `3e77f0`, `3e7800` | `0065bfd0` / `0065c000` | projection de la case (8, 7) |
| `3e7810` | `0073cdfc` | **acteur 0** : `+0xe0`/`+0xe2` (case) et `+0x240`/`+0x244` (monde) écrits **directement** |
| `3e781c` | `0071ed54(acteur 0, 3)` | `0071b45c` → index de **marche** de la direction 3 (`1`), `+0x2b8 = 3` |
| `3e7824` | `0071b24c` | `+0x2f8`/`+0x2fc` (cible) relus depuis la case `+0xe0` |
| `3e7830` | `0071ed8c(acteur 0, 1)` | `0071b45c(…, 0)` → `+0x2b8 = 0` et index d'**arrêt** de la direction quittée (`6`) ; `+0x320 = 007298d4()` ; `0071b7fc` → `+0x330` |
| `3e783c`→`3e7850` | idem acteur 1 | `0071ed54(acteur 1, 2)` → marche `0`, puis arrêt `5` |
| `3e7864` | `006f3dfc(file, 1)` | focus Manny |

Réponses aux trois questions du lot :

1. **Aucun déplacement pas à pas** : `0073cdfc` écrit la position en clair
   (case + monde). Il n'y a ni durée ni vitesse à chiffrer — et donc rien à
   inventer.
2. `008699d4` (copie de l'ancre) est appelée par `00499958`, c'est-à-dire au
   pas de file `006f3dfc` : elle ne touche **que** la caméra, jamais la
   position d'un acteur (relais `camera-dialogue-niveau2`, point 1).
3. L'index laisse **l'arrêt** de la direction quittée (`SYNTHÈSE` ci-dessous) :
   `animation(0, 3, 0) = 6` pour Sid, `animation(0, 2, 0) = 5` pour Manny. La
   frame de marche (`1` / `0`) ne vit que le temps de `0071ed54`, dans la même
   image : elle n'est jamais dessinée.

## 2. La cause du slide

Le client écrivait `walker.world` seul. La **direction** (`+0x2b8`) restait
celle de la marche en cours, la **case** `+0xe0` et la **cible** `+0x2f8`
restaient périmées, et `+0x320` (horloge d'arrêt) n'était pas reposée. Donc
`0071b508` (`advance`) continuait de faire un pas à chaque image avec la
direction périmée pendant que l'index posé était celui de l'arrêt : l'acteur
glissait, figé sur une frame d'arrêt. C'est exactement le retour du 30 décembre.

## 3. Correction

- `walkers.rs` : `Herd::place` (0073cdfc + 0071b24c : case, monde, cible, clé),
  `Herd::story_walk` (0071ed54 : position si fournie, direction + index de
  marche, cible) et `Herd::story_stop` (0071ed8c : direction 0, index d'arrêt,
  `+0x320 = now`, `+0x330 = 8000 + rand % 4000`).
- `village.rs` `place_second_story` : appelle ces trois-là dans l'ordre du
  binaire, avec `now = get_time() * 1000` (même horloge que `Herd::stamp`).
  La signature ne change pas (`hud.rs` hors périmètre).

## 4. Tests

`the_second_story_places_sid_without_sliding` : après `story_walk`, l'index est
`1` (marche de la direction 3) et la direction `3` ; après `story_stop`, index
`6` (arrêt), direction `0`, position `project(8,7) = (24,180)` ; puis 4 s
d'images sans aucun déplacement.
