# 111 — V1 : placer les deux occupants comme l'original

Complète [108](108-v1-marche.md). Le retour du propriétaire (essai du
30 décembre) : « les deux personnages étaient sur la même case, alors que ce
n'est pas le cas dans le vrai jeu, et un seul semblait marcher ». Les deux
symptômes viennent du même défaut : **l'identité d'un acteur dans la liste
triée des placements**. La marche elle-même et la pose n'étaient pas en cause.

Sources : dump privé (`~/tmp/reborn-exports/all.txt`) sauf `0071ee64`, absente
du dump, décompilée dans une copie jetable du projet Ghidra
(`/home/yatomi/tmp/ghidra_proj_v1place`, `-noanalysis`).

## 1. `0071ee64` décompilée en entier

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /home/yatomi/tmp/ghidra_proj_v1place
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /home/yatomi/tmp/ghidra_proj_v1place iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71ee64
```

(`/tmp` est plein : la copie jetable va sous `~/tmp`.)

La fonction commence par `if (*(char *)(param_1 + 0x310) == '\0') goto
LAB_0071f0bc;` : la remise à zéro de `+0x310` par `006cc45c` envoie un acteur
inactif directement au contrôle de case, sans machine d'état. Le reste est
conforme à 108, plus le tranchant de `LAB_0071f080` :

```
LAB_0071f080:
    (**(*param_1 + 0xd8))(param_1);
    FUN_0071c0fc(param_1);                        // le pas
    iVar2 = *(int *)(param_1 + 0x274);
    iVar3 = (**(code **)(*param_1 + 0xa8))(param_1);
    if (iVar2 != iVar3) FUN_0073b768(param_1);    // réinsertion dans la liste triée
LAB_0071f0bc:
    uVar6 = (**(*param_1 + 0xf8))(param_1, x, y); // 0071f2d8 franchissable
    if ((uVar6 & 1) == 0) {
        uVar6 = FUN_0065d4f0(UI+0x458, x, y, 0x6f0, 1, 1, 0x6f4, 0xffffffff);
        if (((int)uVar6 != -1) && ((int)(uVar6 >> 0x20) != -1))
            FUN_0073c23c(param_1, uVar6);
    }
```

## 2. Le placement : la recherche part bien de la case de l'acteur

`x` et `y` sont `(int)(short)param_1[0x1c]` et `(int)param_1[0x1c] >> 0x10`,
soit la case **de l'acteur** (`+0xe0`/`+0xe2`). Il n'y a aucune origine
commune : chaque acteur repart de sa propre case, comme notre
`Herd::first_free(cell)`.

**L'original ne tient pas de grille d'occupation pour les acteurs.** Ni
`0065d4f0` (lecture seule par `0065d178`), ni `0073c23c` (elle écrit seulement
`+0xe0`, `+0xe2`, `+0x240`, `+0x244`), ni `0071b508` (le pas) n'écrivent dans
la grille de collision : elle ne porte que les parcelles et les empreintes des
objets posés. La grille `UI+0x458` est la même pour tous les acteurs et pour
le placement des bâtiments ; la marquer modifierait le reste du jeu. Rien
n'est donc ajouté de ce côté.

## 3. La cause réelle : un acteur repéré par son rang dans la liste triée

Le binaire garde **l'objet acteur lui-même** dans la liste triée des éléments
du village (`0073b768` le réinsère quand il change de case). Notre client
recopie les placements dans un `Vec<Placement>` trié et notait dans le
`Walker` son indice (`at`) dans ce vecteur.

Or `006cc45c` insère les acteurs **après** le tri des objets, un par un, par
`0052fd10` (insertion devant les clés égales). Sur le cache du propriétaire :

| acteur | clé | feuille | rang d'insertion |
|---|---|---|---|
| 0 | `0x30cc000` | 5 | inséré en 173 |
| 1 | `0x30cbfff` | 3 | inséré en 173, l'acteur 0 passe en 174 |

L'acteur 0 gardait donc `at = 173`, qui désigne désormais le placement de
l'acteur 1. Au dessin, la recherche du premier `at == index` donnait
l'acteur 0 pour le placement 173 (feuille 3), et le placement 174 (feuille 5)
restait à sa position de chargement. Résultat : la feuille 3 dessinée à la
position de l'acteur 0 — donc **sur la case de l'acteur 0 au chargement**,
avec la feuille 5 immobile juste à côté — et un seul des deux qui bouge.
C'est mot pour mot l'essai du propriétaire.

## 4. Correctif

- `crates/reborn-app/src/loading/village.rs` : `Placement` porte
  `walker: Option<usize>` (le rang de l'acteur dans le `Herd`), plus l'indice
  du placement. `insert_sorted` (0052fd10) insère clé et placement ensemble ;
  `shown` (00551f60) rend la position et l'animation du marcheur porté, ou
  celles de l'objet fixe.
- `crates/reborn-app/src/loading/walkers.rs` : le champ `Walker::at` disparaît,
  il n'avait plus de sens.

## 5. Contrôles

Journal temporaire (retiré ensuite) sur
`/var/tmp/reborn-p55.qVWSpREh`, `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1` :

```
placement 173 porte le marcheur 1 feuille 3 monde [-216.0, 204.0]
placement 174 porte le marcheur 0 feuille 5 monde [72.0, 204.0]
...
t=8890  feuille 5 rang 0 monde [96.0, 192.0]   anim 6   (case (10,6))
t=8890  feuille 3 rang 1 monde [-48.0, 120.0]  anim 5   (case (4,6))
t=15962 feuille 5 rang 0 monde [40.4, 159.8]   anim 2
t=15962 feuille 3 rang 1 monde [-105.5, 90.7]  anim 2
```

Les deux acteurs sont posés sur deux cases distinctes par `0065d4f0` (masque
`0x6f4`, depuis `(10,7)` et `(4,13)`), et chacun avance de son côté : 1 548
images tracées pour chacun, sans collision ni case commune.

## 6. Reste ouvert

- **`0073b768`** (réinsertion dans la liste triée après un changement de case,
  visible en `LAB_0071f080` grâce à `+0x274` et au slot `+0xa8`) : la liste des
  placements n'est toujours pas réordonnée au fil de la marche. C'est le point
  V1-f déjà consigné ; il ne joue pas sur la case occupée.
- **Branche sociale** de `0071ee64` : inchangée (V1-e).
- Le cas court de la branche d'inactivité
  (`+0x2f4 == variante*9 + 4` et `00856934` vrai) n'est pas repris ; la
  direction de repos de variante 0 ne produit jamais l'animation 4, l'écart
  n'a pas d'effet visible ici.
