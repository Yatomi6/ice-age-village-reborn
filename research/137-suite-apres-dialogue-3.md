# 137 — La bulle orange de quête est portée par l'acteur QuestNPC

Suite de [135](135-suite-quete.md), dont le rendu (consigne sur le HUD P0) est
**refusé par le propriétaire**. Description du propriétaire :

> « Dans le vrai jeu, il y a un dialogue avec Sid avec la quête au-dessus de son
> personnage qui marche, dans une sorte de bulle orange sur laquelle il faut
> cliquer. »

Toutes les adresses sont celles du dump `~/tmp/reborn-exports/all.txt`
(20 233 fonctions). Le binaire local `libiceage.so` (APK possédé) a été lu pour
les tables virtuelles : **le dump est décalé de `+0x100000`** par rapport aux
adresses du fichier (`"165c6d1"` du dump = `"/24"` à `0x155c6d1` du fichier,
`DAT_01986850` = 24 à `0x1886850`). C'est la clé qui manquait pour lire les
vtables.

## 1. La bulle est un sprite de l'acteur, pas une fiche du HUD

Table virtuelle `01934c40` du QuestNPC (lue dans `.rela.dyn` du `.so`, addend
des `R_AARCH64_RELATIVE` de `0x1834c40`) :

| Slot | Fonction | Rôle |
|---|---|---|
| `+0xd0` | `0071e3bc` | crée le sprite `+0x128` |
| `+0xf8` | `0071f2d8` | case franchissable (déjà décodé, V1) |
| `+0x110` | `0071b12c` | feuille du corps (`/46`, variante) |
| `+0x60` | `0071c050` | dessin du corps, échelle `zoom × 0,75` |

Les slots `+0x00/+0x08/+0x10/+0x18/+0x60/+0xa8/+0x110` redonnent exactement les
fonctions déjà établies par [92](92-marcheurs.md) et la fiche V1 (destructeurs,
mise à jour `0071ee64`, marche, échelle) : la table est bien celle du QuestNPC.

### `0071e3bc` — le sprite de la bulle

Appelé par le constructeur `0071e1f8` (donc pour chacun des trois acteurs que
`006cc45c` crée) :

- `00457c9c(local, &DAT_0165c6d1, 3)` : la chaîne est **`"/24"`** (relue dans le
  `.so` à `0x155c6d1`) ; `006e1844(gestionnaire, "/24", 4)` → ressource
  **`24_004`** ;
- `00856494(pv, &ressource, 0, 0)` crée l'objet sprite, stocké en **`+0x128`** ;
- `0085664c(sprite, 0x30, 0, 0)` : dans `0085664c`, le deuxième argument va en
  `+0x1c` et `00856824` donne le nombre d'images de cette animation, mis en
  `+0x20`. **`0x30` est donc l'animation 48**, pas une image.

Vérifié sur le cache du propriétaire (`~/iav-cache/meta/24_004.bin`,
`textures/24_004.png`) : l'animation 48 de `24_004` n'a **qu'une image**
(aframe 159 → frame 70, module 43, image 85 × 104 à `(1392, 124)`), de bornes
**`x = −42, y = −100, w = 85, h = 104`** : c'est une **bulle orange** à contour
blanc, queue vers le bas, ancrée 100 px au-dessus du point de l'acteur. La
frame 48 (l'image 48, prise pour cible au premier essai) est un dinosaure :
`0085664c` prenait bien un indice d'animation.

### `0071eae8` — quand la bulle apparaît

Pour chaque acteur (`006cc798` l'appelle à chaque mise à jour), `0071eae8`
parcourt la liste des définitions de quête, cherche celle dont le champ
**`+0x104`** vaut le numéro d'acteur **`+0x340`** (`006cc45c` le pose :
`*(int *)(param_1 + 0x68) = iVar7`, soit l'offset `0x340`), puis :

- quête **en attente** (`+0x52` non nul) → `+0x2a6 = 1` (bulle visible) ;
- sinon → `+0x2a6 = 0` et `+0x2a7 = 1` (déjà servie) ;
- hors correspondance → `+0x2a6 = 0`, `+0x344 = −1`, `+0x338 = 0`.

Le champ `+0x104` est borné à douze partout : `006cd5c8` indexe par lui la
table `01671fe0` (douze entrées, repli `0x1f`). C'est le **numéro de
personnage** qui porte la quête. Dans la définition `21_003` c'est le champ
nommé `intro_flag` dans `QuestDef` : les entiers y sont rangés `a` `+0xf0`,
`b` `+0xf4`, récompenses `+0xf8`/`+0xfc`/`+0x100` (research/23),
`intro_flag` `+0x104`, `quest_id` `+0x108` (`006ca48c` passe bien `+0x108` à
`0068ebac`). `intro_flag` ne prend que les valeurs 0..7 et 11 sur les 1 320
quêtes — la plage des douze acteurs.

`Breeding1` (la seule quête ouverte au niveau 2, [135](135-suite-quete.md)) a
`intro_flag = 0` : la bulle est sur **l'acteur 0**, le premier des deux acteurs
que le client anime.

### `0073c2bc` — le dessin (slot `+0x80` de `01934d90`)

- sort si `+0x128` est nul ou si `+0x2a6` est nul ;
- position : `FUN_00869bcc(&DAT_019ac2e8, {+0x240, +0x244})`, la même
  projection que le corps (`0073c1b0`) ; branche `land_lock` : centre de la
  case, sinon la bulle est décalée de `param_2` (nul dans le seul appelant
  vivant : `0052bde0` → `00551f60(param_1, 0, 0, 0, …)`) ;
- `008565dc(x, y, sprite)` position, `008565f4(sprite, 0xff)` opacité,
  `008565e4(0x3f800000, sprite)` **échelle 1,0** — le corps, lui, passe par
  `0071c050` avec `DAT_019ac320 × UI+0x11e50 × 0,75` ;
- corps `+0x110` dessiné avant, bulle après, dans le même appel de dessin.

**Ancrage** : l'argument d'écran est le point projeté de l'acteur sans
retouche (`param_2 = 0`), et `00856608` ne prend que le sprite (les trois
floats que le décompilé lui attribue sont les `+0x250/+0x254/+0x258` de
l'élément, laissés à 1,0 par `0073b144`). Ce sont donc les **bornes de
l'image** qui placent la bulle : `−42, −100, 85 × 104` pour `24_004`
animation 48, soit **100 px au-dessus du point de l'acteur**, la queue
descendant à 4 px sous ce point. `+0x2a0` est remis à zéro par `0073b304` et
ne sert que de verrou du corps (`0071c050`), pas à la bulle.

**Couche** : `00551f60` parcourt la liste triée `+0x1de8` dans l'ordre et,
pour chaque élément, appelle `+0x60` (corps) puis `+0x90` et `+0x80` (bulle)
sur **le même élément**. La bulle est donc dessinée dans le passage de
l'acteur, à sa profondeur — pas dans un calque au-dessus.

### `0073cb08` — le clic

`0073cb08(acteur, 0, 0)` rend 1 si le doigt (`0072a9c0(0, &x, &y)`) tombe dans
le rectangle du **même sprite `+0x128`** (`0085678c` image courante,
`0078bbfc`/`0078baac` rectangle, `0078b758`/`0078b784` bornes de frame), à
condition que `+0x2a7` soit nul et que `+0x2a6` soit non nul. Son seul
appelant est `005522d0` (choix de l'élément sous le curseur), branche
`+0x2ab ≠ 0 && 0073cb08(...) ≠ 0`.

Le rectangle est `position du sprite + bornes de l'image`, bornes comprises
(`local_58 <= x <= local_50 && local_54 <= y <= local_4c`), et la position est
réécrite à chaque image par `008565dc` : la zone cliquable **suit l'acteur qui
marche**. Le test du corps (`0073c548`) passe avant : un clic sur le
personnage lui-même n'atteint pas la bulle.

**État inverse** : `006c89b0` remet `+0x52` à zéro dès qu'il construit le
dialogue, donc `0071eae8` éteint `+0x2a6` à l'image suivante. `0071ec94`
(slot `+0xd8`) fait de même quand `006ca7c8` ne trouve plus la quête offerte
et que `UI+0x950` vaut 2 ou que le drapeau 3 est posé.

`0071f160` sert le clic : si `+0x344 ≠ −1` et `+0x2a7 = 0` →
`006c89b0(gestionnaire, +0x344, 1, 0)`, `004973e0(UI, 9)`, puis `0071eae8`.

### `006c89b0` — le dialogue d'acceptation

Avec la quête en attente (`+0x52` non nul), `006c89b0` construit le dialogue
`006f36cc` avec le texte `loc_intro` de la définition (`+0x78`, ex.
`Quest_Intro_Breeding1`) et les boutons `MessageCashConfirmYes` /
`MessageCashConfirmCancel`, puis remet `+0x52` à zéro : **c'est le dialogue
avec Sid**, et la bulle disparaît à l'acceptation. La branche `+0x52` nul
repose `sfx_ui_open`, `006caac0` et `00499b1c(UI, 6|4|3|5, 1)` selon le nom de
la quête.

### L'ouverture de la quête : `006c9af0`

`006c9af0` (appelé par `006c57b8`, après la montée de niveau) crée
l'enregistrement de quête (`00836490`, 0x58 octets), y copie le nom (`+0x38`),
pose `+0x50 = 0`, **`+0x52 = 1`**, `+0x54 = 1`, construit le texte
`Quest_Intro_*` de la définition, puis `006ca48c(gestionnaire, record, 0)` et
enfin `004e7784(UI, &nom, −1)` — l'écran de dialogue du second dialogue.
`006ca48c`, sur sa branche normale, **laisse `+0x52` à 1** (il ne le remet à
zéro que quand une tâche préalable manque) : la bulle reste donc armée pendant
que le dialogue de la quête s'ouvre.

### `0071e6bc` — le vrai dessin du QuestNPC (slot `+0x80` de `01934c40`)

La surcharge du QuestNPC, absente du dump mais présente dans `.rela.dyn`
(`0x1934cc0` → addend `0x61e6bc`), a été déassemblée
(`llvm-objdump -d --start-address=0x61e6bc`). C'est elle qui dessine la bulle ;
`0073c2bc` n'est que l'implémentation de base (`01934d90`).

1. `004954a4(UI, 3)` vrai → `+0x2a6 = 0` (bulle éteinte) ;
2. sort si `+0x128` est nul ou si l'entier 16 bits `+0x2a6` vaut 0 ou dépasse
   `0xff` — l'octet bas est la visibilité, l'octet haut `+0x2a7` le drapeau
   « déjà servie » ;
3. `0073c1b0` (projection) donne le point, la hauteur de l'image du corps
   (`0078baac`) l'ajuste, puis `008565dc` pose le sprite `+0x128` ;
4. l'alpha est un fondu : `004929b8(UI, 0x58)` = 30 000, les champs `+0x34c`
   (1 000 ms) et `+0x350` (1 000 ms) de l'acteur et le compteur
   `gestionnaire+0xf8` donnent `w8 ∈ 0..255`, écrit par `008565f4` ;
5. `0085686c(sprite, 0)`, `008565e4(1,0, sprite)`, `00856964(sprite)` — le
   blit de la bulle ;
6. **l'icône de la quête** : `006e1844(gestionnaire, "/34", 1)` = `34_001`,
   `0078b868(icône, 0x46)` sur la bulle donne la hauteur de l'image 70 (104),
   puis `0078bf54(icône, police UI+0xb60, animation, 0, x, y − trunc(0,5 ×
   104), 1,0)`. L'animation est le champ **`+0x358`** de l'acteur, posé par
   `0071eae8` depuis **`+0xf0` de la définition** (`QuestDef::a`), remplacée
   par `0x42` (66) quand elle vaut 0.

Contrôle sur le cache : `34_001` compte 367 animations ; l'animation **36**
(le champ `a` de `Breeding1`) est une image 52 × 48 aux bornes
`(−26, −25)` : un **œuf** — cohérent avec `Breeding1`.

### `00499958(UI, n)` — l'acteur s'arrête et la caméra se pose sur lui

Seul appelant `006f611c` (pas d'action du script de quête). Pour l'acteur dont
`+0x340` vaut `n` :

- `0071ed54(acteur, 2)` puis `0071ed54(acteur, 0)` : `0071b45c(param, 0)` remet
  la direction à zéro (`+0x2b8`), c'est-à-dire **l'arrêt** ;
- `0071b7fc(acteur)` : nouvelle durée de trajet ;
- `008699d4(&DAT_019ac2e8, {x, y − (DAT_0198695c >> 2) / DAT_019ac320})` :
  la copie de l'ancre caméra (translation seule, pas de changement d'échelle).
  `DAT_0198695c = 640` (lu dans le `.so`), donc **160 px divisé par
  l'échelle** au-dessus du point de l'acteur.

Si l'acteur `n` n'existe pas, `006f3618` ferme le dialogue en cours et
`UI+0xb28` retombe à zéro (`00499a7c`).

## 2. Ce qui est retiré du client

Le lot `suite-quete` peignait, sur la couche P0 du HUD, le `loc_hint` de la
quête dans la bulle 109 avec la flèche 52 vers l'onglet des quêtes. Aucune
fonction du dump ne relie cet onglet ni cette bulle à `006ca48c` : les raisons
de le retirer sont celles de [135](135-suite-quete.md) §1 (message
`Quest_NewQuest` libéré, panneau 8 non décodé, `TutorialsTutorial_Quest_*`
sans appelant). Fichiers repris : `loading/quest.rs` (constantes de la bulle),
`loading/hud.rs` (consigne supprimée), `loading/intro.rs` (`done()` retiré).

Le dessin de la bulle a été branché au lot suivant (`village.rs`,
`walkers.rs`) : voir §3.


## 3. Ce que le client fait maintenant

- `village.rs` charge `24_004` par nom (`Sheet::named`, `sprite_archive` ne
  désigne pas l'archive 24), résout l'animation 48 en image (frame 70) et
  garde ses bornes comme ancrage.
- Dans `Projection::draw`, pour le marcheur dont le numéro d'acteur
  (`walkers::Walker::actor`, `+0x340`) vaut le porteur : un `Item`
  `Content::Frame` de `24_004` est poussé **juste après** l'élément du
  marcheur (même clé de tri), au même pivot, échelle `[1., 1.]`, suivi de
  l'icône `34_001` (animation du champ `+0xf0`) au point
  `(x, y − trunc(0,5 × hauteur))`. Le rectangle `pivot + bornes` est mémorisé.
- `00499958` : à la première image de l'offre, l'acteur porteur est arrêté
  (`walkers::Herd::stop`) et `update_camera` pose la caméra sur lui
  (`y − 160 / échelle`).
- `hud.rs` pose le numéro d'acteur à l'ouverture de quête (`006c9af0`) et le
  passe à la scène au dessin ; un relâchement dans le rectangle (`0073cb08`)
  sert le clic (`0071f160`) : journal + `+0x52 = 0`, la bulle s'éteint.

## 4. Reste ouvert (U038)

- Le **dialogue d'acceptation** (`006f36cc`, `Quest_Intro_*`,
  `MessageCashConfirmYes/Cancel`) n'est pas décodé : le clic sur la bulle
  éteint la bulle et journalise, il n'ouvre pas encore l'écran.
- L'état « quête en attente » (`+0x52`) n'est pas modélisé dans
  `reborn-core` : le client le porte dans le HUD (posé par `006c9af0`, effacé
  par le clic). La sauvegarde `IceAgeQuestStatuses` ne contient pas ce drapeau.
- `006cd5c8` et `006ce860` (panneau de quête) restent à décoder.
- Le `param_2` de `0073c2bc` : nul dans le seul appelant du dump, à confirmer
  quand d'autres appelants seront relus.
