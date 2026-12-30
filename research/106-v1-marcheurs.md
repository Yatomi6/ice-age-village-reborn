# 106 — Marcheurs du village : chemin de démarrage, masque et groupe /46

Complète [90](90-marche.md) et [92](92-marcheurs.md). Les trois points laissés
ouverts par le digest V1 sont ici refermés sur le dump privé
(`~/tmp/reborn-exports/all.txt`, 20 233 fonctions) et sur les relocations de
`libiceage.so` (ELF + 0x100000). Aucune valeur n'est reprise d'une capture.

## 1. Chemin pris au démarrage

`004a5218` appelle `004c8b64`, qui charge le village. Dans son corps, après
`004bd030`, `004c0e54` et `004c02d4`, on lit exactement :

```
FUN_004c8d..  FUN_006cc45c()   // crée les acteurs QuestNPC
              FUN_006c57b8()   // positionne si UI+abe et UI+ac0 sont nuls
```

`006c57b8` teste `UI+0xabe` puis `UI+0xac0` (tous deux nuls dans le dump) et
enchaîne `006c9af0`, `006c7e48(param, −1)` puis `006cc798`. Toutes les
écritures relevées sur ces deux octets sont nulles :

| Écriture | Effet |
| --- | --- |
| `0049cf14`, `004ca7b4`, `004d1708`, `00531cf0`, `006da8cc` | `+0xabe = 0`, `+0xac0 = 0` |
| `004bcc38` | `*(u16*)(+0xabe) = 0x100` → `+0xabe = 0`, `+0xabf = 1` |
| `006a3608` | entier en `+0xac0` d'un état de mini-jeu (kungfu), pas l'objet UI |

Le seul écrivain non nul de `+0xac0` (`006a3608`, compte à rebours de 1000 ms)
appartient à l'état de mini-jeu `KungFuScrat` : son receveur n'est pas l'objet
rendu par `00486d00`. Sur l'objet UI, `+0xabe` et `+0xac0` restent donc nuls,
et le chemin complet `006cc45c → 006c57b8 → 006c9af0 / 006c7e48(−1) /
006cc798` est pris au chargement du village.

Conséquence : `006cc45c` termine par `006cc798` puis remet `+0x310` à zéro pour
les acteurs 0 et 1 (masqués), et `006c57b8` repasse derrière, ce qui les
réactive (`006cd254` remet `+0x310` à 1). Les acteurs sont donc visibles dès la
fin de `004c8b64`.

## 2. Masque réel au moment de la recherche

`0065d37c` reçoit le masque en quatrième argument. Son unique appelant est
`006cc798` (`--called-by` sur le dump : `0x006cc798` seul), qui transmet le
littéral `0x801` :

```
uVar9 = FUN_0065d37c(uVar4, uVar6, uVar7, 0x801);
```

Origines par acteur (`+0x340`), lues dans le `switch` de `006cc798` :

| Acteur | Origine |
| --- | --- |
| 0 | (10, 7) |
| 1 | (4, 13) |
| 2 et 5 | (7, 9) |
| 3 | (9, 9) |
| 4 | (7, 7) |
| 6 | (9, 13) |
| 7, 9, 11 | (10, 9) |
| 8, 10, 12 | aucune recherche (saut vers `switchD_006cc830_caseD_8`) |

Le défaut du `switch` réutilise `uVar9`/`uVar10` de l'acteur précédent : la
position de l'acteur 8 dépend donc de celle de l'acteur 7.

Sémantique de `0065d37c`, relue ligne à ligne : si la case d'origine porte le
masque, elle est renvoyée telle quelle ; sinon une spirale cherche la
**première case qui porte le masque**. Les quatre directions se succèdent dans
l'ordre 1 (`x+1`), 0 (`y+1`), 3 (`x−1`), 2 (`y−1`) avec deux longueurs de
branche qui augmentent tour à tour (1, 1, 2, 2, 3, 3, …), et toute sortie de
grille rend `(−1, −1)`. Un index vaut `x + largeur × y`.

Or `0x801` contient le bit `0x01` (case vide, research/26). Dans `start.data`,
la grille est initialisée à `0x401` : chaque case libre porte donc le masque et
la recherche rend immédiatement l'origine. Une case occupée par un objet perd
le bit `0x01` (`0x65ce10`) et ne porte pas `0x800` : la spirale s'y engage
alors jusqu'à rencontrer une case libre. C'est un **placement sur la première
case libre autour de l'origine**, pas une recherche de bâtiment.

Sur le cache du propriétaire, les deux acteurs activés tombent donc sur
`(10, 7)` et `(4, 13)`, soit les mondes `[72, 204]` et `[-216, 204]` par
`0065bfd0`/`0065c000` (`24 · (x−y)`, `12 · (x+y)`).

## 3. Résolution du groupe /46

Le chargeur est `006e1f58(monde, chaîne, indice)` (appelé par `0071b354`,
`0071ed8c`, `0073b7a4`, `004bfba0`, …). Il fait :

1. `0047c288(dst, chaîne, 1, −1)` : sous-chaîne à partir du deuxième caractère ;
2. `atoi` de cette sous-chaîne : `"/46" → 46` ;
3. index de sprite `= indice % 100 + ((46 × 100 − 0x11f8) >> 1) = indice + 0`.

`0x11f8` vaut 4600 : le groupe `/46` est la base, `/48` ajoute 100, `/50` 200,
etc. La table des sprites de l'archive est donc indexée par
`200 × (groupe − 46)/2 + indice`, ce qui recoupe `sprite_archive`
(`46 + 2 × (id / 100)`). Pour `/46` :

| Indice | Archive | Animations | Variantes |
| --- | --- | --- | --- |
| 3 | 46_003 | 9 | 1 |
| 4 | 46_004 | 18 | 2 |
| 5 | 46_005 | 27 | 3 |
| 7 | 46_007 | 1 | — |

Le constructeur `0071e1f8` transmet pourtant l'indice 3 aux trois acteurs :
c'est `005328a4`, appelé juste après par `006cc45c`, qui réaffecte le groupe
par le slot `+0x110` (relocation 01934d50 → `0071b12c`) :

| Acteur | Indice `/46` | Variante `+0x2f0` | `+0x354` |
| --- | --- | --- | --- |
| 0 | 5 | 0 | 1 |
| 1 | 3 | 0 | 1 |
| 2 | 4 | 0 | 0 |
| 3 | 4 | 1 | 0 |
| 4 | 5 | 1 | 0 |
| 5 | 6 | 0 | 0 |
| 6 | 6 | 1 | 0 |
| 7 | 6 | 2 | 0 |
| 9 | 5 | 2 | 0 |
| 11 | 5 | 2 | conditionnel |

La variante est le quatrième argument de `0071b12c`, écrit en `param_1 + 0x5e`
(`0x5e × 8 = 0x2f0`). La table du digest est donc confirmée. Les acteurs 0 et 1
passent par
`LAB_00532b50` (`+0x354 = 1`) même sans quête, seule condition qui les sauve du
test `+0x344 == −1 && +0x354 == 0` de `006cc798`. L'acteur 2 reste inactif.

Le groupe `/46` se résout sans ressource manquante pour ce circuit : les
indices 0 à 3 (marche), 4 (arrêt), 5 à 8 (transition d'arrêt) tombent dans le
premier bloc de neuf animations de chaque archive, décalé de neuf par la
variante `+0x2f0` (0 pour les acteurs 0 et 1). `0071b45c` demande bien l'indice 3 pour la direction 1
et 12 pour la direction 1 de la variante 1 : c'est le même calcul
`base + 9 × variante`, pas deux demandes simultanées.

`46_007` (75 octets dans le cache, une seule animation) n'est **pas** touché
par ce circuit : il est demandé par `006e872c`, dans le circuit Villager
(research/90), avec l'entrée 7. La question de la ressource manquante ne
concerne donc que le circuit Villager, qui reste ouvert.

## 4. État visible après le placement

`006cc798` enchaîne par acteur : `006cd254` (`+0x310 = 1`, `0071e350` pour
l'horodatage, `0073cdfc` pour la position de case et de monde, `0071b24c` pour
la position cible, `0073d254(acteur, 0)` qui rend `+0x2a0 = 0`, `0071ed8c`),
puis `0071ed54(acteur, 3 si acteur 0 sinon 2)` et enfin `0071ed8c(acteur, 0)`.

`0071b45c` calcule l'index par direction, plus neuf fois la variante ; la
deuxième passe lit la direction posée par la première avant de la remettre à
zéro (`+0x2b8`) :

| Acteur | Direction posée | Index après `0071ed54` | Index final (`+0x2f4`) |
| --- | --- | --- | --- |
| 0 | 3 | 1 | 6 |
| 1 | 2 | 0 | 5 |

Les acteurs restent donc figés sur l'animation d'arrêt de leur direction, avec
`+0x57` (direction de déplacement) à zéro : ils sont visibles, immobiles.

## 5. Dessin

- Projection : `0073c1b0` recompose `+0x240`/`+0x244` par `00869bcc`, soit la
  même transformation d'écran que les objets (`screen`).
- Échelle : `0071c050` applique `DAT_019ac320 × UI+0x11e50 × 0,75`, où
  `DAT_019ac320` est la copie de `UI+0x8c8` (facteur de zoom de la scène). Le
  sprite lui-même porte le profil `006e21f8` du groupe `/46` : `0x40000000`
  (2,0) pour les indices 3 à 7 quand `01986044` vaut 1.
- Tri : `0071c298` produit `priorité × 0x1000000 + (y << 12) + colonne`, avec
  la priorité 3 posée par `0073b304` en `+0x284`. Les marcheurs s'insèrent donc
  dans la même liste que les objets, avec `villager_key(3, …)`.

## 6. Ce qui reste ouvert

`0071ee64` (slot `+0x10` de la table 01934c40, mise à jour de la marche) et
`0071f2d8` (slot `+0xf8`, test de case franchissable) sont absents du dump.
Une passe Ghidra en lecture seule (`-readOnly -process libiceage.so`) n'a
trouvé aucune fonction à `0071ee64`. La mise à jour du circuit Villager
(`00722068`) manque aussi. La sélection de direction `0071bbb4` est décodée
(quatre tirages de `0072ac14` modulo 4, deux cases de marge, repli sur
`0065d6cc`), mais sans le test de case et sans le point d'entrée qui la
déclenche, aucun déplacement n'est implémenté : la marche elle-même reste une
inconnue déclarée.
