# 114 — Panneau `0xb` : composition, dessin et fermeture

Suite du lot [`112`](112-suite-cablage.md). Le câblage de la sortie du
tutoriel ouvre le panneau `0xb` (`00497640(UI, 0xb, 0, 1)`). Cette note
établit ce qu'il affiche et par quoi il se ferme. **Aucune vérification
visuelle** : toutes les valeurs viennent du dump
(`~/tmp/reborn-exports/all.txt`) et de la table `19_011` du cache local.

## 1. La table `19_011` (74 fiches) et l'initialisation `005e0850` cas `0xb`

Une fiche de type 1 fait 30 mots : `word[0]` type, `word[1]` id, `word[2..4]`
position, `word[5]` sprite, `word[6]` frame, `word[7]` (−1), `word[9]` bouton,
`word[10]` visibilité, `word[27..29]` ancrage. Une fiche de type 7 fait 16
mots : `word[2..4]` position, `word[5..7]` largeur, hauteur, `word[7]` zone
cliquable, `word[10]` drapeaux d'ancrage (`005536bc`).

`005e0850` cas `0xb` (lignes du dump autour de `case 0xb:`) fait, dans
l'ordre :

| Appel | Effet |
|---|---|
| `fiche 8` → `word[10] = 0` | éteinte (id 36, sprite 202 frame 27) |
| `fiche 9` (`+0x48`) → frame `0xb7` | planche, sprite 202 ; `0xb8` si `UI+0x11fe8` (monde dino) |
| `004cbf70(UI, 0xb, i)` pour 10, 12, 15, 19, 21 | éteint les boutons secondaires (type 1 et `word[9] != 0`) |
| `fiche 11`, `fiche 16` → `word[7] = 0` | zones éteintes (ids 19 et 25) |
| `fiche 18` → `word[7] = 1` | active la zone CONTINUE |
| `004e3c54(UI, 0xb, 0x11)` | rallume la fiche 17 (bouton, sprite 200 frame 27) |
| `006563b4(fiche 17 + 0xc0, UI, 004d1858, 0)` | pose le rappel `004d1858` sur la fiche 17 |

`004cbf70` et `004e3c54` ne touchent que les fiches de type 1 dont
`word[9] != 0` (`+0x5c` de l'objet sprite mis à 0 ou 1).

## 2. Le dessin (bras `563060` et `565c88`)

Le dessin par fiche est `0055e820(UI, panneau, i)` : il lit `word[2]`
(position), `word[5]` (largeur ou sprite) et `word[6]` (hauteur ou frame),
calcule le centre `x + w/2`, `y + h/2` (utilisé par les textes), puis saute
dans une table par panneau (`0x1659640`). Pour le panneau `0xb` l'arm est
`563060`, qui délègue immédiatement :

- fiches 47 à 61 (`sub w24, w25, #0x2f`) → table `0x165a418` : **cases de
  déblocage**, non décodées (U038) ;
- tout le reste → `565c88` :
  - fiche 14 (0xe) → `MessageLevelUpUnlock`, sous condition que la liste des
    déblocages `UI+0x1d40` soit non vide ;
  - fiche 16 (0x10) et fiche 18 (0x12) → `MainContinue` sur la fiche ;
  - fiche 23 (0x17) → `MessageLevel_%i` si le niveau courant est `< 0x6f`,
    sinon `MessageLevel_Generic_%i` ;
  - fiche 24 (0x18) → même texte, mais conditionné à `word[10]` de la fiche 8
    (éteinte à l'init) : jamais dessiné ;
  - fiche 25 (0x19) → `MessageLevel_Number` (« LEVEL %d »), ancrée hors écran
    à `(-722, -410)` ;
  - fiches 11, 13, 16, 20, 22 → rien (`break`).

Les textes passent par `0053f500(échelle, UI, police, texte, cx, cy, largeur
de la fiche, alignement 3, 10000)`. L'échelle passée vaut `0x3f800000` (1.0) :
la fonction ne calcule le rétrécissement que si `param_1 == 0.0`, donc **pas de
rétrécissement** ici. L'alignement `3` centre sur `(cx, cy)`.

Composition retenue dans le client, dans l'ordre de la table :

| Fiche | Type | Contenu | Position |
|---|---|---|---|
| 0 | image | sprite 30_001 frame 0 (fond) | (480, 319) |
| 4, 5, 6, 7 | image | sprite 36_004 frames 11, 0, 0, 0 | (230, 110), (581, 110), (651, 110), (721, 110) |
| 9 | image | sprite 28_002 frame 183 (planche) | (481, 423) |
| 14 | image | sprite 28_002 frame 85 : **bornes nulles**, donc rien | (475, 474) |
| 17 | image | sprite 28_000 frame 27 (bouton) | (483, 573) |
| 18 | texte | `MainContinue`, centré | centre (484, 569.5) |
| 23 | texte | `MessageLevel_<niveau>`, centré, ancré largeur | centre (480.5, 299.5) |
| 62 à 72 | image | sprite 26_001 frames 22, 23, 24 (décor) | 11 positions de la table |

`005536bc` : une fiche de type 7 dont le bit 0 de `word[10]` est posé suit la
largeur d'écran (`x * width / 960`), le bit 1 la hauteur (`y * height / 640`) ;
une fiche de type 1 lit les mêmes bits dans `word[28]`. Seule la fiche 23 porte
`word[10] = 5` ; aucune fiche image affichée n'a de drapeau.

## 3. La commande de fermeture

La chaîne établie :

1. `0049d4c8` (parcours des panneaux ouverts) appelle
   `00553e64(UI, 0xb)` ;
2. `00553e64` appelle `005540c4(UI, 0xb, i)` pour **chaque fiche de type 7 dont
   `word[7]` est non nul** — il n'y a pas de test de souris dans `00553e64` ;
3. `005540c4` cas `0xb` teste le niveau courant contre `UI+0xb18` et le drapeau
   `UI+0xb34`, écrit le texte de partage `Level %d` / `Level %d reached`
   (`00803a68`), puis appelle `004d1858(UI)` et `00510318(UI, 10000000, 1)` ;
   si `UI+0xb34` est nul, il ne fait rien et retombe sur `UI+0x11fff = 1` ;
4. `004d1858` ferme `0x2b` si `UI+0x17cb`, `0xb` (`004bcc38(UI, 0xb)`) et `0xc`
   si `UI+0x17ac`, puis enchaîne `004e7784` (second dialogue) et joue
   `sfx_ui_confirm`.

`004bcc38(UI, 0xb)` : `004bcc38` ne prend que deux arguments (le troisième des
sites d'appel est un reliquat de décompilation). Le cas `0xb` écrit
`*(u16 *)(UI + 0xabe) = 0x100`.

Zones cliquables du panneau après l'init (`00553e64`) :
`1, 2, 3, 13, 18, 20, 23, 24, 25, 47, 49, 51, 53, 55, 57, 59, 61`. La fiche 18
est le rectangle 168 × 71 à `(400, 534)` posé sous le sprite du bouton
CONTINUE ; la fiche 23 est le bandeau du message.

Ce qui **reste ouvert** (U038) : `UI+0xb34` n'est jamais mis à 1 dans le dump
(seulement remis à 0 deux fois) et `UI+0xb18` n'est jamais écrit ;
`UI+0x11fff`, écrit par le cas `0xb`, n'est jamais relu. Le client garde donc
`EXIT_SKIP_B34` et `EXIT_UI_17F2` en paramètres et ferme sur le clic dans une
zone cliquable, ce qui est la seule lecture soutenable des sources.

## 4. `0050b734` : la relance « noter le jeu », pas le panneau

`0050b734(UI, compteur, drapeau)` n'est appelée nulle part dans le dump (aucun
appelant, ni direct ni par `cases.py --addr`). Son corps :

- garde `player+0x274 < 2` et `player+0x2e4 != -1` ;
- conditions `player+0x2e8 < 5`, `player+0x35b`, `player+0x360` ;
- valeurs de réglage `0x142`, `0x143`, `0x323` (`0067cd78`) ;
- écrit `player+0x2e4` et `player+0x2e8` (compteurs de sollicitations), pose
  `DAT_019ab76a = 1` et le bit 0 de `UI+0x8e0` (drapeau « déjà proposé ») ;
- ouvre la boîte `006f36cc` avec `IOS_RateGame_Rate_MSG`,
  `MessageCashConfirmYes` / `MessageCashConfirmCancel` et les rappels
  `LAB_00522f7c` / `LAB_00523580` ; la chaîne `3.6.9a` sert de garde de version.

C'est la demande de notation du magasin, sans rapport avec la composition du
panneau `0xb` : elle n'est pas modélisée et aucun écran du client ne doit
l'afficher. Ses compteurs (`player+0x2e4/+0x2e8`) comptent aussi les montées de
niveau, d'où la confusion possible.

## 5. Ce qui reste non établi (U038, complété)

- cases de déblocage 47 à 60 et bandeau 61 : contenu, images, textes ;
- `MessageLevelUpUnlock` et la liste `UI+0x1d40` (`006b0210` / `006aea64`) ;
- `MessageLevel_Generic_%i` : index du texte ;
- `UI+0xb34`, `UI+0xb18`, `UI+0x11fff`, `UI+0x17f2`, `UI+0x11ff7` et le
  battement `UI+0xcd1` bit 1 ;
- `0050b734` (hors panneau).
