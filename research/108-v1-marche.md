# 108 — V1 : qui écrit `+0x2b8`, donc qui fait marcher les QuestNPC

Complète [106](106-v1-marcheurs.md). Le verrou du lot `v1-marcheurs` était :
après la pose, `+0x2b8` vaut 0 et `0071c0fc` ne fait pas un pas. La question
était « qui écrit `+0x2b8` non nul ? ». Elle est refermée ici.

Toutes les adresses viennent du dump privé (`~/tmp/reborn-exports/all.txt`,
20 233 fonctions) sauf les cinq fonctions citées au § 1, créées dans une copie
jetable du projet Ghidra (`/tmp/ghidra_proj_v1marche`, `-noanalysis`).

## 1. Les deux absentes du dump, décompilées

`tools/ghidra/DecompNew.java` sur une copie jetable du projet :

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_v1marche
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj_v1marche iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71ee64 0x71f2d8
# (le enregistrement échoue sur « Disk quota exceeded » : la sortie texte
#  suffit, rien n'est réinjecté dans le projet partagé.)
```

Le même appel a donné `0x71e4b8` (slot `+0x108`) et `0x71e58c` (slot `+0x100`),
également absentes, et utiles au § 3.

Le reste de la vtable `01934c40` est dans le dump sauf : `0071e374`,
`0071e388` (slots `+0x0`, `+0x8`), `0073c1e4/e8/ec` et `0073c530/34/38`
(petits thunks), `0073d058`, `0073ba18/1c`, `0073c2a8`, `0073e798`,
`0073d27c`, `0071e6bc` (`+0x80`), `0071f274` (`+0xa0`), `0071f26c` (`+0xc8`).
Aucune n'est sur le chemin de la marche.

## 2. La réponse : `0071ee64` → `0071ed0c` → `0071b45c`

`0071b45c(param_1, param_2)` est le **seul** écrivain de `+0x2b8`
(`*(uint *)(param_1 + 0x2b8) = param_2`, ligne 489737 du dump). La valeur
écrite est son second argument.

`0071ed0c` — qui n'a **aucun appelant** dans le dump — est appelé par
`0071ee64`, la **mise à jour du QuestNPC, slot `+0x10` de la table
`01934c40`** (relocation `1834c50` → `61ee64`) :

```
0071ed0c(param_1):
    uVar1 = 0071bbb4(param_1, 0)      // direction choisie
    0071b45c(param_1, uVar1)          // +0x2b8 = direction  ≠ 0
    0071b7f4(param_1)                 // → 0071b70c(param_1, 1) : case cible
    0085664c(sprite, +0x2f4, −1, 0)   // joue l'animation
```

et `0071ee64` l'appelle au bout d'un temps d'arrêt :

```c
// 0071ee64, branche « pas d'autre acteur à moins de 2 cases »
if (*(int *)(param_1 + 0x2b8) == 0) {          // à l'arrêt
    if ((now - *(u64 *)(param_1 + 0x320)) < 0xfa1) {   // 4001 ms
        // cas court : « animation d'arrêt finie » (00856934), non repris
    } else if (*PTR_DAT_01984190 == 0) {
        FUN_0071ed0c(param_1);                 // ← départ
        *(u64 *)(param_1 + 0x320) = now;
    }
} else {                                        // en marche
    if ((now - +0x320) <= +0x330) {             // +0x330 = durée du trajet
        if ((now - +0x328) < 0x1389 || 0071b9b8(param_1, 1) == 0)
            goto fin;                           // +0x1389 = 5001 ms
        +0x328 = now;
    }
    FUN_0071b45c(param_1, 0);                   // arrêt : +0x2b8 = 0
    +0x320 = now;
    FUN_0085664c(sprite, +0x2f4, −1, 0);
    FUN_0071b7fc(param_1);                      // +0x330 = rand % 4000 + 8000
}
fin:
    (**(*param_1 + 0xd8))(param_1);             // 0071ec94
    FUN_0071c0fc(param_1);                      // le pas
```

**Chaîne complète, donc :** `00551770` (mise à jour des éléments du village
actif, `UI+0xacd` non nul) appelle le slot `+0x10` de chaque élément →
`0071ee64` → après 4001 ms d'arrêt `0071ed0c` → `0071bbb4` (choix de
direction) → `0071b45c` écrit `+0x2b8 ≠ 0` → `0071c0fc` (appelé par `0071ee64`
lui-même et par `006b9054`) → `0071b508` déplace.

`0071ee64` est visible dans `00551770`, qui parcourt la liste
`*(UI+0x1de8)[couche]` et appelle pour chaque élément `+0x10`, puis `+0xb0` :

```c
// 00551770, quand UI+0xacd est posé
plVar5 = *(long **)(*(long *)(param_1 + 0x1de8) + (long)param_2 * 8);
...
(**(code **)(*plVar1 + 0x10))(plVar1);
```

Le drapeau `UI+0xacd` est le même que celui de `006b9054`, qui appelle
`0071c0fc`. C'est l'état « village vivant ».

## 3. Ce que fait réellement un pas

- **Vitesse** (`0071b12c` = slot `+0x110`, appelé par `005328a4`) :
  `+0x314 = (**(*param_1 + 0x100))(param_1)` = `0071e58c`, indexé par le
  numéro d'acteur `+0x340`, qui lit la table à `UI+0x728` (douze flottants,
  écrits par `004c…` ligne 283460) :
  `0.61, 0.71, 0.6, 0.56, 0.7, 0.55, 0.36, 0.55, 0.44, 0.21, 0.5, 0.7` aux
  décalages `+0x00 … +0x2c`. `0071e58c` lit `+0x08` pour l'acteur 0 (**0.6**),
  `+0x0c` pour l'acteur 1 (**0.56**). Puis `+0x318 = vitesse × 24`
  (`DAT_01986848`) et `+0x31c = vitesse × 12` (`DAT_0198684c`).
- **Déplacement** (`0071b508`) : `x ±= (dt/1000) × +0x318`,
  `y ±= (dt/1000) × +0x31c`, avec `dt = UI+0xcc0` en ms.
  Direction 1 : `x−, y−` ; 2 : `x+, y+` ; 3 : `x−, y+` ; 4 : `x+, y−`.
- **Case cible** (`0071b70c`, appelé par `0071b7f4`) : la case courante
  décalée par la direction ; si elle n'est pas franchissable, la cible n'est
  pas réécrite. `0065c030`/`0065c044` donnent le monde :
  `12·(cx−cy)` et `6·(cx+cy) + 6` (le `+ DAT_01986854` de `0065c044`).
- **Franchissable** (`0071f2d8`, slot `+0xf8`) :
  `(case & 1) || (case & 0x800) || case == 2` **et** `(case & 0x400) == 0`.
  Les parcelles libérées (`0x001`) sont donc franchissables, les cases
  `0x401` (hors parcelle) non — c'est le contraire du masque `0x801` de la
  recherche de pose.
- **Arrivée** (`0071b508`) : à moins de 9 (soit `(DAT_0198684c >> 2)²`, 3
  unités au carré) de la cible **et** case suivante fermée → la position est
  collée sur la cible et le pas rend 0. Le même collage a lieu si la case
  atteinte après le déplacement n'est pas franchissable.
- **Choix de direction** (`0071bbb4`) : tirage `0072ac14() % 5` ; à l'arrêt
  (`+0x2b8 = 0`) jusqu'à dix tirages `rand % 4 + 1` exigent **deux** cases
  libres dans l'axe testé. Détail relevé à l'assembleur (`0x61be90`, table
  `0x15745c4`) : le tirage 0 teste `(x, y−1)`, 1 teste `(x, y+1)`, 2 teste
  `(x−1, y)`, 3 teste `(x+1, y)`, mais la direction rendue vaut `tirage + 1`,
  soit la direction perpendiculaire à celle qui vient d'être vérifiée. C'est
  le comportement du binaire ; il est reproduit tel quel.
- **Horloges** : `+0x320` (départ/arrêt), `+0x328` (dernier test de voisin),
  `+0x2c8` (dernier test social), `+0x330` (durée de trajet),
  `+0x30c` (pas accomplis dans la case), `+0x308` (drapeau « case changée »).

## 4. Deux points laissés ouverts

- **Branche sociale** (`0071ee64`, `(now − +0x2c8) > 60 000` ms *et* un autre
  acteur à moins de `21_000` réglage `0xc1` = 2 cases, test `0071b84c`) : elle
  appelle `0071e660` / `0071e660` + `00721f44` / `0070c5a4`. Non reproduite :
  elle demande `+0x288`/`+0x28c` (emprise de l'acteur, posée par le slot
  `+0x48` de la classe de base `0073b144`) et le circuit Villager. Le test de
  voisinage est en place avec une emprise nulle (valeur du constructeur de
  base) ; quand il est vrai, la mise à jour saute la machine d'état comme le
  binaire, sans jouer la salutation.
- **Échelle du monde** : la scène du client projette les cases par
  `GRID.half = [24, 12]`, le binaire par `DAT_01986850/54 = 12/6`
  (`0065bfd0`, `0065c000`). Les cibles et les vitesses de la marche suivent
  l'échelle de la scène (facteur 2) pour rester cohérentes avec le placement
  existant ; l'écart d'échelle lui-même appartient au lot `v1-taille`.
