# 184 — La caméra du dialogue niveau 2 (écart V7)

Écart **V7** : « Après le niveau 2, la caméra ne doit pas bouger pendant le
dialogue entre Sid et Manny » (essai du 30 décembre 2026). Sources : dump
`~/tmp/reborn-exports/all.txt` (adresses Ghidra) et `libiceage.so` ARM64
extrait pour ce lot (`/tmp/reborn-cam`, **hors dépôt**) ; adresse ELF =
Ghidra − `0x100000`.

## 1. Le binaire recentre bien l'ancre — c'est prouvé

`006f611c` (action de file, portée par la vtable `01932ba0`) :

```c
*(param_1 + 8) = 1;
uVar1 = FUN_00486d00();                    // UI
FUN_00499958(uVar1, *(undefined4 *)(param_1 + 0x20));   // numéro d'acteur
```

`00499958` cherche l'acteur dont `+0x340` vaut ce numéro et, **s'il existe**,
saute en `00499a00` :

- `0071ed54(acteur, 2)` puis `0071ed54(acteur, 0)` ;
- `0071b7fc(acteur)` ;
- `008699d4(&DAT_019ac2e8, {x, y − (DAT_0198695c >> 2) / DAT_019ac320})`
  — l'instruction est `bl 0x7699d4` à l'ELF **`0x399a60`** (Ghidra
  `0x499a60`), dans la branche atteinte seulement quand l'acteur est trouvé.

`008699d4` est une copie immédiate de deux flottants (`*a = *b`, 12 octets,
aucun seuil, aucun lissage — le lissage est `00869bcc`, réservé à la caméra
de navigation avec ses seuils 50 et 0,4). Et `DAT_019ac2e8` **est** la caméra
de dessin : `00497444` projette case → écran par
`(int)(DAT_019ac2e8 + (px − (DAT_01986960 >> 1)) / DAT_019ac320)`. Écrire
l'ancre déplace donc la vue, à l'image suivante, sans transition.

## 2. L'action est bien celle du dialogue niveau 2 (`004e7784`, cas 2)

`004e7784` (décompilation en échec dans le dump : lu en assembleur) place
l'acteur 0 en **(8, 7)** puis, dans le seul cas `param_2 == 2`
(`cmp w19, #0x2` à l'ELF `0x3e77c0`), enfile dans cet ordre :

| ELF | Instruction | Effet |
|---|---|---|
| `0x3e7864` | `bl 0x5f3dfc` avec `w1 = 1`, `x0 = 0x18ac3a8` | `006f3dfc(file, 1)` → focus **acteur 1 (Manny)** |
| `0x3e7870` | `bl 0x5f3c24` avec `w1 = 0x3e8` | `006f3c24(1000)` : l'attente du lot `second story` |
| `0x3e7874` | `ldrb w8, [x20, #0xb34]` | les sept répliques, sautées si `UI+b34` |
| `0x3e8604` | `bl 0x5f3dfc` avec `w1 = 0` | `006f3dfc(file, 0)` → focus **acteur 0 (Sid)**, y compris sur le saut (`cbnz` vers `0x3e85f8`) |

La file est pompée par `006f3fdc(&DAT_019ac3a8)` (`004a5bb0`, état `param_2 == 1`,
une fois par entrée), qui appelle le slot `+0x10` de l'action — donc `006f611c`.
Le numéro `1` du pas est un numéro d'acteur : `006f60d4` l'écrit en `+0x20`
et `00499958` le compare à `+0x340`.

**Conclusion 1 : le binaire recentre la vue sur Manny à l'entrée de la
séquence, puis sur Sid à la sortie. Le `pan` du client est fidèle ; il n'est
pas la cause de V7.** La formule du client (`y − FOCUS_LIFT / zoom`,
`Pan::new` = copie immédiate) reproduit exactement `008699d4`, y compris
l'absence de lissage (`008699e0` recale l'origine du suivi sur l'ancre).

## 3. Ce qui reste ouvert

Le propriétaire constate malgré tout une caméra qui bouge « avec le dialogue ».
Deux différences de **moment**, non tranchées (hud.rs, hors périmètre de ce
lot) :

1. le binaire enfile le focus **à l'entrée du niveau 2** (`004e7784`), avant
   l'attente de 1000 ms et avant la première réplique ; le client applique le
   focus à l'ouverture de `SecondScreen`, donc sur l'image où le dialogue
   paraît ;
2. le binaire recentre **deux fois** (Manny puis Sid) ; le client aussi, sauf
   si `story_actor` ne repasse pas par `Some(0)` en fin de file.

Ni l'un ni l'autre ne retire la copie d'ancre : la seule façon de faire
« ne pas bouger la caméra » serait d'inventer contre `0x499a60`. Aucune
capture de l'original ne permet de trancher — entrée `UNKNOWNS` proposée.

## 4. 2ᵉ passe — le retour sur Sid est fluide (essai du propriétaire)

Consigne du propriétaire après le premier jet : « la caméra doit se déplacer
**fluide**ment sur Sid après le dialogue ». Le pas de sortie `006f3dfc(0)`
(`004e8604`) écrit l'ancre (008699d4, copie immédiate) mais c'est le suivi
`00869bcc` — `nouveau = (cible − courant) × cam[0xe] + cam[0x14]`, facteur
0,4 et seuil 50 des appels de navigation `0050c79c` / `0050ce44` — qui ramène
la vue, par glissement et non par saut. `Pan::glide` reprend ce suivi sur la
durée `MOVE` (008699fc) et **arrive** sur l'ancre ; `Pan::new` (copie
immédiate) reste réservé à l'aller sur Manny (`006f3dfc(1)`).

`update_camera` échantillonne désormais le `pan` même sans aperçu d'habitat :
sans cela le glissement n'aurait jamais avancé après le dialogue.
