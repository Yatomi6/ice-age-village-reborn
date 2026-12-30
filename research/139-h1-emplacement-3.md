# 139 — H1 : la case proposée ne peut pas quitter les parcelles ouvertes

Écart **H1** (habitat du paresseux proposé au mauvais endroit). Troisième
reprise. Trois valeurs refusées par le propriétaire : `(8, 3)` (lot
`pose-habitat`, [97](97-pose-habitat.md)), `(10, 3)` (lot `h1-emplacement`,
[127](127-h1-emplacement.md)) et `(8, 0)` (lot `h1-emplacement-2`,
[136](136-h1-emplacement-2.md)).

**Cible du propriétaire** : la case proposée est *en dessous à gauche* de
`fun_stonedrawingwall` `(4, 3)`, *de l'autre côté du chemin* (`env_road` en
`y = 6`, `x = 0..7`, plus la colonne `x = 7`), donc **au-delà de `y = 6`**.

Méthode changée : partir du dessin, de la confirmation, de la projection, des
parcelles et de l'ordre des panneaux — au lieu de deviner la case de départ.

Sources : `libiceage.so` ARM64 privé, dump des 20 233 fonctions
(`~/tmp/reborn-exports/all.txt`, `tools/cases.py`), et **cinq décompilations
Ghidra** dans une copie jetable du projet (`/tmp/ghidra_proj_h1e3`,
`-noanalysis`) pour la seule zone absente du dump, `0x004c4210`–`0x004c54f7`
(`tools/ghidra/DecompNew.java`, `Asm.java`). Copie supprimée après usage.
Aucune capture.

## 1. Le dessin de la case : le fantôme est un objet du monde

- `004d5a1c` (`LAB_004d68c0`, aperçu né de l'entrée de panneau `UI+11ebc`) et
  `00498d84` (confirmation, `sfx_ui_confirm`) créent l'objet fantôme
  (`0x2c8` octets, `00714304`) et le posent par
  `0073c23c(objet, x, y)` : **le pivot vaut `project(x + w, y + h)`**.
- `006f0a28` (mode placement) clone ce fantôme **à la même case** lue dans
  `objet+0xe0` (`0073c23c(param_1[0x12], (short)*(obj+0xe0), ...)`). Il n'y a
  donc pas d'autre « case proposée » : celle du dessin est celle du fantôme.
- Aucun contour/curseur de case n'existe pour cette pose : `0073de04` (contour
  de tuile) n'est appelé que par `00721d20` (jauge hors pose).

## 2. La confirmation écrit la même case

`00498d84` : `004bcc38(UI, 0xd, 0)` referme le panneau **avant** de lire le
centre écran, puis `local = (écran/2)`, `00497504`, `00666b94`/`00714304`,
`004da8c4`, `0073c23c(objet, x, y)`, `0065d4f0`, `0073c23c` de nouveau, puis
`00497fc8` (entrée dans la couche 0). C'est **exactement** la chaîne déjà
rejouée : aperçu et pose confirmée partent du même point.

## 3. Le masque contient toujours `0x400` — invariant décisif

Assembleur de `0065d0d4` (script `Asm.java`, 0x0065d0fc / 0x0065d110) :

```
mov  w8, #0x606
orr  w8, w3, w8        ; masque | 0x606
```

Or `0x606 = 0x400 | 0x200 | 0x4 | 0x2`. La surcharge ne remplace ce masque que
si `param_8 != -1` ; `004d5a1c` et `00498d84` passent `0xffffffff`, donc le
test de collision vaut toujours `(case & 0x646) != 0`.

`0065bdbc` remplit **toute** la grille de `0x401` (assembleur 0x0065be0c :
`mov w12, #0x401`) ; `0065ce74` efface les bits demandés, `0065ce10` les pose.
`004bba68` n'efface `0x400` que sur les parcelles du fichier de carte, avec
`7 × 7` **en dur** (assembleur 0x004bbe6c/0x004bbe70 : `orr w3, wzr, #0x7`,
`orr w4, wzr, #0x7`, puis `mov w5, #0x400`).

Conséquence : **toute case rendue par `004da8c4` → `00531dc4` → `0065d4f0`
appartient à une parcelle dont le bit `0x400` a été effacé.** Avec `start.data`
(parcelles `(0, 0)` et `(7, 0)`, 7 × 7), l'ensemble des cases atteignables est
`x ∈ [0, 13]`, `y ∈ [0, 6]`. La zone exigée par le propriétaire (`y ≥ 7`) est
donc **hors d'atteinte de la chaîne**, quelle que soit la case de départ. Les
trois valeurs refusées sont les trois seules sorties possibles de cette
famille de départs.

## 4. L'ordre des panneaux (pivot des trois échecs) est confirmé

- `005e0850`, cas `0x13` (boutique) : `00552ddc(param_1, 1)` en première
  instruction (ligne 311814 du dump). `00552ddc` monte le compteur
  `UI+0x11fe0`, écrit **le centre caméra** `DAT_019ac348` avec l'ancre
  courante, puis pose l'ancre sur le cadrage du panneau `(-159, -370)`.
- `004945ec` (appui sur l'offre `ani_sloth`) appelle
  `00497640(param_1, 0xd, 0, 1)` sans refermer `0x13` : le panneau `0xd`
  s'ouvre **après** `0x13`.
- `005e0850`, cas `0xd` : `00552ddc(param_1, 1)` en première instruction
  (ligne 311571) : le centre caméra reçoit l'ancre **déjà** écrasée par le
  panneau `0x13`, soit `(-159, -370)`.
- `004bb754` (rechargement du village) réécrit l'ancre à `(-56, 147)`
  (`local_38 = 0x43130000c2600000`) : c'est bien l'ancre du village, pas le
  cadrage.

Le départ reste donc `00497504(-159, -370)` → case `(-18, -12)`.

## 5. Le profil neuf : `U034` est tranchée (fonction absente du dump)

`0x004c4278` (création du village) est **absent du dump** : la plage
`0x004c4210`–`0x004c54f7` n'y figure pas. Décompilée dans la copie jetable :

- chemin **profil neuf** (`004ba74c` ne rend pas de carte sauvegardée) :
  `004bba68(UI, [UI+0xa10], 0, 0, nom vide, 0xffffffff)` → **`param_3 = 0`,
  le filtre de création ne s'applique pas**. Les 759 objets de `start.data`
  sont créés, y compris le mur et les routes.
- le chemin filtré (`param_3 = 1`, seuil `[UI+0xa14]`) n'est pris que
  **lorsqu'une carte sauvegardée existe** (branches `iVar11 == 0/1`).
- `U034` est donc close : ni `(4, 3)` ni une grille vide ne peuvent venir de
  là.

`004c6dc4`, appelé juste après sur ce même chemin, crée de surcroît trois
`land_lock` (marqueurs de terrain verrouillé) en `(14, 0)`, `(7, 14)` et
`(0, 14)`, avec `+0xe4 = 0`. Le modèle `land_lock` **n'existe dans aucune
table** (`21_000`…`21_030`) : `0073b570(0)` rend un masque nul et l'objet garde
l'empreinte `1 × 1` de `0073b304`, donc ces marqueurs ne posent ni ne lèvent
aucun bit. Ils ne déplacent rien.

## 6. Où la preuve s'arrête

Pour que le fantôme tombe dans la zone du propriétaire (`y ≥ 7`), il faut que
**la recherche échoue** et que l'origine bornée soit conservée :

| Condition | Ce que dit le binaire |
|---|---|
| `00531dc4` ne trouve aucune empreinte sans `0x400` | impossible : les parcelles `(0,0)` et `(7,0)` sont ouvertes, `(0,0)` est libre de `0x400` |
| l'origine vaut une case `y ≥ 7` | exige un centre caméra dont `cell_y ≥ 7` : seul `(-56, 147)` (`(4, 7)`) le donne, or le panneau `0x13` l'a déjà écrasé (`§ 4`) |

Autrement dit, dans une grille fidèle à `start.data`, **aucune combinaison** de
centre caméra et de recherche ne produit une case au-delà du chemin. Le seul
scénario qui collerait à l'observation du propriétaire serait : centre caméra
resté sur l'ancre du village `(-56, 147)` → origine `(4, 7)`, **et** grille
sans parcelle ouverte. Les deux conditions contredisent chacune une preuve du
binaire (`§ 3`, `§ 4`). Il manque donc **un** maillon, qui n'est pas dans la
zone décompilée :

- soit un appel qui remplit la grille de `0x401` **après** `004bba68` sans
  ré-ouvrir les parcelles (`00536688`, `004bb754` : tous deux appellent
  `0065bdbc` **avant** `004bba68`) ;
- soit une ouverture de terrain avant la pose (seul écrivain connu de `0xa41` :
  `0051744c`, atteint par l'achat `00517a30` → `00517218`) ;
- soit une carte différente de `start.data` à ce moment-là.

Piste neuve relevée en chemin : `005060c8` (mise à jour du village, garde
`param_1+0xd14`, `+0xf56`, `006430a0()+0x954`) enchaîne `004ba4fc`, puis
`004bb754` (remise à `0x401` par `0065bdbc`, `004bba68(..., param_3 = 1,
param_6 = -1)` donc **sans objet**, puis **l'ancre réécrite à `(-56,147)`**),
puis `004c743c`. Les parcelles y sont ré-ouvertes (la boucle de `004bba68`
n'est pas filtrée), et `004c743c` ne fait rien des `land_lock` puisque leur
modèle est introuvable (`00683f84` rend 0). Cette séquence rendrait bien le
centre caméra à `(4, 7)` au panneau suivant, mais la recherche y répond
`(4, 3)` : elle ne donne pas `y ≥ 7` non plus.

## 7. Ce que le lot livre

- Aucune quatrième case inventée : la valeur rejouée reste `(8, 0)` et le
  commentaire de tête le dit.
- Un test déterministe nouveau, `fresh_profile_never_reaches_beyond_the_road`
  (`crates/reborn-core/src/village.rs`) : sur la grille du profil neuf, aucun
  départ de la zone visible ne rend une case `y ≥ 7`. C'est la borne prouvée
  du § 3, vraie indépendamment de l'écart.
- Entrée `UNKNOWNS` proposée pour l'intégrateur :
  `U038 — case attendue de la pose de l'habitat (H1)`.
