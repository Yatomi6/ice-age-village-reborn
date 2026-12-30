# 169 — B4 eau animée : le facteur `+0x254` de `/58` entrée 6

Suite de [165](165-b4-eau-animee-3.md). Question unique : le fond de la
boutique P19 pave `/58` entrée 6 avec `SHOP_BACKDROP_METRIC = 2.`
(`crates/reborn-app/src/loading/village.rs`). Ce `2.` est-il sourcé ?

## Réponse : **2,0**, confirmé

| Étape | Preuve | Résultat |
|---|---|---|
| Écrivain du champ | `00795324(valeur, feuille)` → `*(undefined4 *)(*(long *)*param_2 + 0x254) = valeur` | seul écrivain, appelé par `006e1844` et `006e21f8` |
| Choix de la valeur pour `/58` | `006e21f8` : `strcmp(__s1,"/58") == 0` (ligne 93 du corps) | branche dédiée |
| Garde d'entrée | `if ((1 < param_4 - 5) && ((param_4 \| 4) != 4)) return;` → pour `param_4 = 6`, `1 < 1` est faux | la garde **passe** |
| Valeur, `bVar1` vrai (`DAT_01986044 == 1`) | `cur (param_4 == 6)` → `LAB_006e24b4` | `uVar5 = 0x40000000` |
| Valeur, `bVar1` faux | `cur (param_4 == 6)` ne saute pas vers `LAB_006e24bc`, retombe sur `LAB_006e24b4` | `uVar5 = 0x40000000` |
| Conversion | `0x40000000` = **2,0f** IEEE-754 | `00795324(2.0, feuille)` |

**Les deux branches convergent sur `0x40000000`**. Aucun chemin de `006e21f8`
n'écrit autre chose que 2,0 pour `/58` entrée 6 (les valeurs 1,3333 =
`0x3faa3d71` et 2,5 = `0x40200000` ne concernent que les autres feuilles :
`/46` entrées 3..7 → 1,3333, chemin `LAB_006e24bc` → 2,5 pour les entrées hors
table).

## Conséquence

`SHOP_BACKDROP_METRIC = 2.` reste tel quel, avec la provenance
`006e21f8` + `00795324` sur `+0x254`. Le pas de pavage
`[168, 42] × zoom × 2` reste sourcé.

## Commandes

```bash
python3 tools/cases.py --addr 0x6e21f8 --show --lines 40
sed -n '88,154p' /tmp/f6e21f8.c     # corps du /58 et LAB_006e24b4 / 24bc / 24c0
python3 tools/cases.py --addr 0x795324 --show --lines 30
```

## Limite

Non vérifié : l'état de `DAT_01986044` / `DAT_019ac29a` au démarrage réel (les
deux branches donnant 2,0, la réponse est indifférente à leur valeur).
