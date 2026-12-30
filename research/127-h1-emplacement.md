# 127 — H1 : le filtre de création de `004bba68` et la case proposée

Écart **H1** (habitat du paresseux proposé au mauvais endroit). Complément de
[97](97-pose-habitat.md), [81](81-marche-placement.md) et
[91](91-camera.md).

Sources : `libiceage.so` ARM64 privé, adresses Ghidra (base d'image
`0x100000`). `llvm-objdump -d --start-address=0x3c4278` (l'adresse fichier
`0x3c4278` est l'adresse Ghidra `0x4c4278` : l'écart est de `0x100000`).
En lecture seule, aucune copie du projet Ghidra.

**La fonction `004c4278` manque au dump** des 20 233 fonctions : c'est le
début de la chaîne qui choisit le fichier de carte. Toute la première partie
est donc relue en assembleur.

## 1. La fonction `004c4278` (étape de chargement du gameplay)

`00643f34` inscrit `004c4278` au slot `+0x50` de la liste des étapes de
chargement (`-- LOADING GAMEPLAY :`) ; aucun appel direct.

Ordre des opérations :

| Adresse | Effet |
|---|---|
| `004c4408` | `[UI+0xa10] = 1` (entrée 1 de la table statique `0x19ab770` : `start.data`) |
| `004c4410`–`004c4464` | tests `006869b0(19)`, `(20)`, `(21)` : `2`, `3`, `4`, ou `3`/`4` selon `DAT_019ac291` |
| `004c4470`–`004c4480` | `[UI+0x11fe8]` non nul → `[UI+0xa10] = 6` (`start_dino.data`) |
| `004c4490`–`004c4498` | `00832968(UI+0xb8)` : écrit `~00746500() & 1` dans l'octet `UI+0xe8` |
| `004c4544`–`004c458c` | calcul de `w20` (voir §2) |
| `004c45ac` | `004ba74c(UI, &données, &longueur, *00642ca4())` |
| `004c45b0`–`004c45c0` | `données == 0` ou `longueur < 1` → `004c4628` ; sinon aiguillage sur `w20` |
| `004c4628` | `004bba68(UI, [UI+0xa10], param_3 = 0, param_4 = 0, "", param_6 = -1)` |
| `004c45d8` (`w20 == 0`) | `004c54f8(UI, données)` puis `004bba68(UI, [UI+0xa10], param_3 = 1, param_4 = 0, "", param_6 = [UI+0xa14])` |
| `004c46f8` (`w20 == 1`) | `004c59a0(UI, données)` puis `004bba68(…, param_3 = 1, param_4 = 0, "", param_6 = [UI+0xa10])` |
| `004c4748` (`w20 == 2`) | `004c6014(UI, données)` |
| `004c51dc` | ancre caméra `DAT_019ac2e8` = `(-56, 147)` (`0x43130000c2600000`) |

## 2. `w20` vaut toujours 0

`00832968(UI+0xb8)` (appelé en `004c4498`, avant tout aiguillage) écrit
`~00746500() & 1` dans l'octet `UI+0xb8+0x30 = UI+0xe8`. `00746500` est la
lecture du paramètre `isHDPlusData`. `00832a3c(UI+0xb8)` relit cet octet.

Déroulé de `004c4544`–`004c458c` :

- `tbnz` sur `isHDPlusData` : si faux, on lit l'octet ; `tbz` sur son bit 0
  mène à `004c458c` (`w20 = 1`) puis, sinon, à `004c4564` ;
- à `004c4564`, un second `00746500` : s'il est faux, `004c4584` (`w20 = 0`) ;
  sinon `csel` : `w20 = (octet & 1) ? 2 : 0`.

Avec `octet = ~isHDPlusData & 1`, les deux cas donnent **`w20 = 0`** :

| `isHDPlusData` | octet | chemin | `w20` |
|---|---|---|---|
| faux | 1 | `004c4564` → `004c4584` | 0 |
| vrai | 0 | `004c4564` → `csel` | 0 |

Conséquence : les branches `w20 == 1` (`004c59a0`) et `w20 == 2`
(`004c6014`) **ne sont pas atteintes** depuis ce point d'entrée.
`004c6014` n'a d'ailleurs aucun autre appelant (vérifié sur toute la
section `.text`).

## 3. Ce qui décide du filtre : le contenu de la carte sauvegardée

`004ba74c` renvoie le contenu de `IceAgeMap` (ou `IceAgeDinoMap` si
`[UI+0x11fe8] & 0xff00ff != 0`) par `004a4608` → `0072af78` → `afopen`.
Le drapeau `param_4` est le premier octet de `00642ca4()`, nul après
`006869e4` (`*param_1 = 0`). Sans fichier, `004a4608` rend `0` et
`*longueur = 0` : la branche `004c4628` est prise.

- **Pas de fichier** (profil neuf) : `param_3 = 0` → `(param_3 & 1) == 0` →
  **création de tous les objets** de `start.data` (`004bba68`,
  `004bc028`) ; `param_6 = -1` n'a alors aucun effet.
- **Fichier lu** : `004c54f8` recharge la carte sauvegardée, puis
  `004bba68` est relancé avec `param_3 = 1` et `param_6 = [UI+0xa14]` : le
  **filtre de création s'applique**.

## 4. `UI+0xa14`

Un seul écrivain dans tout le binaire : `00667184` (via `00486d00` =
`DAT_019ac2d8`), à la fin du chargement d'une entrée sérialisée :

```
sVar2 = *(short *)(entrée + 0xd4);
uVar8 = sVar2 < 4 ? 2 : (sVar2 <= 6 ? 3 : 4);
*(u32 *)(UI + 0xa14) = uVar8;
*(short *)(entrée + 0xd4) = 7;
```

`UI+0xa14` vaut donc **2, 3 ou 4** après un chargement de carte (jamais 1) et
**0** tant que rien n'a été chargé. La valeur zéro n'est pas un cas de jeu :
`switch(param_6)` n'a pas de cas 0 et tombe alors sur « aucune création ».

## 5. Rejeu mesuré (cache `/var/tmp/reborn-p55.qVWSpREh`)

Grille `98 × 98` à `0x401`, parcelles `(0,0)` et `(7,0)` en `7 × 7`,
759 objets de `start.data`, cible `ani_sloth` `4 × 4`, masque `0x46`.
Départ `(4, 7)` (l'ancienne valeur, voir §6) :

| Branche de `004bba68` | objets créés | proposition |
|---|---|---|
| `param_3 = 0` (aucun filtre) | 759 | **`(8, 3)`** |
| `param_6 = 1` (seuil 41) | 586 | `(4, 3)` |
| `param_6 = 2` (seuil 55) | 432 | `(4, 3)` |
| `param_6 = 3` (seuil 69) | 250 | `(4, 3)` |
| `param_6 = 4` (seuil 97) | 16 | `(4, 3)` |
| `param_6` hors 1..4 (dont 0) | 0 | `(4, 3)` |

Le filtre déplace donc la proposition de `(8, 3)` à `(4, 3)` **pour tous
les seuils**, y compris quand il ne crée rien : ce n'est pas le seuil qui
compte, seulement le fait que la branche filtrée est prise. Depuis le
centre caméra `(49, 49)` les deux branches rendent `(10, 3)` (§6).

## 6. La caméra : c'est là qu'était l'écart

`00497504` lit le **centre caméra** `DAT_019ac348`/`DAT_019ac34c`, pas
l'ancre `DAT_019ac2e8`. Les deux structures sont distinctes :

| Rôle | Adresses | Écrivains |
|---|---|---|
| ancre (rendu, `0065bfd0` des cases) | `DAT_019ac2e8` | `004c51dc` et `004bb754` → `(-56, 147)` ; `004d5a1c` après placement ; `00552ddc` au pincement |
| centre caméra (conversion écran → monde) | `DAT_019ac348` | initialiseur statique `0x2c9e7c`, puis `00552ddc` au pincement seulement |

L'initialiseur statique appelle `0086974c` avec
`0065bfd0(49, 49)` et `0065c000(49, 49)` et le zoom `1.0` (constantes
`0x31` chargées deux fois, `fmov s9, #1.0`). Le couple `(49, 49)` est le
milieu de la grille `98 × 98`, et `0065bfd0`/`0065c000` sont les projections
de case : `(0, 1176)` (`24 × (49 − 49)` et `12 × (49 + 49)`).

`00497504` reçoit le pixel du centre de l'écran (`00498d84` pose
`local_1b4 = DAT_01986960 >> 1`, `local_1b8 = DAT_0198695c >> 1`), donc
le terme en pixels est nul et il reste `(int)centre caméra` = `(0, 1176)`,
soit la case **`(49, 49)`** — le milieu de la carte. Aucun écrivain du
centre caméra n'est atteint avant l'ouverture du panneau : ni le
chargement, ni le tutoriel, ni le placement (seul le pincement de zoom
le recopie depuis l'ancre).

L'ancien rejeu prenait l'ancre `(-56, 147)` pour le centre caméra
(`004c51dc`) et démarrait donc en `(4, 7)`. C'est de là que venait la
proposition `(8, 3)`.

Départs mesurés sur le cache (profil neuf, `start.data` complet) :

| Départ | Proposition |
|---|---|
| `(4, 7)` (ancien, ancre) | `(8, 3)` |
| `(49, 49)` (centre caméra) | **`(10, 3)`** |

Avec le filtre de création actif (`param_3 = 1`, seuils 41 à 97) la
proposition ne bouge pas depuis `(49, 49)` : `(10, 3)` dans les deux cas.

## 7. Limites

- L'existence d'un fichier `IceAgeMap` au tout premier chargement d'un
  profil neuf reste ouverte (`U037`) : `004c4278` ne sauvegarde pas, mais
  `004b5114` est appelée en `004c4760` à la fin de la même étape — le
  fichier existe donc dès la deuxième entrée dans le village. Avec le
  centre caméra, les deux branches rendent de toute façon `(10, 3)`.
- Le rendu du client utilise toujours l'ancre `(-56, 147)` comme origine
  (`CENTER`) ; seule la conversion écran → case a été corrigée.
