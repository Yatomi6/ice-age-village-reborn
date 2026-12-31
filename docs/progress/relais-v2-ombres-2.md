# Relais · lot `v2-ombres-2` (écart V4 : ombre des oiseaux)

**État : tranché par le binaire — le jeu d'origine ne dessine pas d'ombre d'oiseau. Aucun code écrit.**

## Résultat

- `00713b44` (ELF `0x613b44`) est bien la fonction de dessin du Critter : elle est lue
  intégralement par `llvm-objdump` (`0x613b44 → 0x613e34`, prologue + `ret` + `br x1` final).
- **Un seul objet de rendu** y est manipulé : `[this + 0x110]`, rechargé à chaque étape.
  Toutes les écritures (`position`, `échelle`, `alpha`, `switch 0..7`, drapeau de mise à jour,
  update du transform) visent ce même et unique nœud → **un seul dessin**, pas de seconde planche.
- Les helpers ont été identifiés par leur propre code (le `.so` est strippé) :
  `0x7565dc` = position `stp s0,s1,[x0,#8]`, `0x7565e4` = échelle `[x0,#0x10]`,
  `0x7565f4` = alpha `[x0,#0x28]`, `0x75686c` = mode `switch w1 0..7` (`[x0,#0x18]`),
  `0x756608` = drapeau `[x0,#0x34]` + reset, `0x756964` = update du transform.
- L'unique `setPosition` (`0x613d64`) ne fait que le flottement vertical de l'oiseau :
  `y += [this+0x244] * [0x1558658] * global[0x1e50]`.
- Conséquence : **rien à implémenter**. `crates/reborn-app/src/loading/birds.rs` non modifié →
  le vol des oiseaux, la marche, la caméra, le HUD et le fond de la boutique sont intacts.
- Note complète : `research/227-v2-ombres-2.md`.

## Commandes exécutées

```bash
llvm-objdump -d --start-address=0x613b44 --stop-address=0x613e40 ~/apks/iav_work/lib/arm64-v8a/libiceage.so   # 197 lignes, 21 BL
llvm-objdump -d --start-address=0x7565dc ... 0x756964   # identité des 6 helpers
llvm-nm -D --defined-only libiceage.so | grep 0x756xxx  # vide : aucun symbole
grep -n -m3 "0x7565dc|0x7565e4|..." ~/tmp/reborn-exports/all.txt   # vide : hors couverture du dump
```

## Limites / suite

- Le seul dessin du Critter étant unique, l'ombre observée dans l'original (si elle existe)
  ne vient pas de cette fonction : piste restante = le **propriétaire** de l'oiseau (boucle de
  rendu du village, `docs/evidence/V2-oiseaux.md`) ou une planche de décor pré-rendue.
  Aucune de ces deux pistes n'est explorée ici (hors périmètre du lot).
- `UNKNOWNS` à ajouter par l'intégrateur : ombre des oiseaux sans source dans le binaire.
