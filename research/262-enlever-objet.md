# 262 — Bouton « Enlever » : bouton, rappel et inventaire

Décodage du 1er janvier 2027 pour le lot `enlever-objet` (problème A de
`docs/progress/problemes-2027-01-01.md`). Le dump des 20 233 fonctions ne
contient pas la région `0055f000`–`0059ffff` (corps de P6 et P7) ni la
fonction du rappel : Ghidra a servi, `-noanalysis -readOnly` sur
`~/tmp/ghidra_proj_shop`, `DecompNew.java` sur la copie jetable
`/tmp/ghidra_proj_enlever` pour créer `004de6e0`.

## 1. La fiche bouton

`005e0850` lie les fiches des deux panneaux de fiche d'un objet posé :

| Panneau | fiche | rappel | rôle |
|---|---|---|---|
| 6 (`19_006`) | 7 | `004ddc94` | déplacer |
| 6 | 4 | `004de6e0` | enlever (ranger à l'inventaire) |
| 6 | 0 | `0049e844` | fermeture (croix) |
| 7 (`19_007`) | 5 | `004ddc94` | déplacer |
| 7 | 2 | `004de6e0` | enlever |
| 7 | 0 | `0049e844` | fermeture (croix) |

Les légendes `MessageContextButtonMove` (langue 1 : « Déplacer ») et
`MessageContextButtonPutAway` (« Enlever ») sont les fiches texte 17 et 18 de
`19_006`, 12 et 13 de `19_007`, posées sous les boutons : `19_006` donne
`17 = (348, 543)` sous la fiche 7 `(316, 484)` et `18 = (504, 543)` sous la
fiche 4 `(474, 484)` ; `19_007` donne `12 = (348, 567)` sous la fiche 5
`(316, 508)` et `13 = (504, 567)` sous la fiche 2 `(474, 508)`. Les deux
boutons partagent la planche `28_000`, frame 47 et appui 51.

Le libellé du message (P33) `MessagePutAway` (« Stocker ») n'appartient pas
à ce bouton : `004de6e0` n'ouvre aucun panneau de confirmation.

## 2. `004de6e0`, corps décompilé

1. Si `UI+0x17a7` est nul, `006f7e3c(UI+0x3b8, 0, 6, 4)` (ou `0, 7, 2` quand
   `UI+0x17cf` est levé) refuse l'action : `sfx_ui_denied`, retour.
2. `if (-1 < *(char *)(IceAgePlayerVO + 0x2b0)) return;`
3. `004bcc38` ferme les panneaux 6, 7, 0x2f (47), 0x67 (103), 0x55 (85),
   0x56 (86) et 0x6d (109).
4. `sfx_put_away`, puis, si `UI+0x710` est nul, `sfx_ui_select` et retour.
5. `0073b5fc` rend la définition de l'élément. Le mot `+0x30` porte le type en
   partie basse et le sous-type en partie haute :
   - type 0 (habitat) : `0069dd68(inventaire, nom, *(short *)(objet + 0xec))`,
     le nombre d'occupants, puis `0069e878` ;
   - type 3, sous-type 9 (`0x90000`) : `00787270` avec la position
     `objet+0x330/+0x334`, marqueur `DAT_019ac2d8+0x8e0 |= 1`, retrait du nom
     de la liste `DAT_019ac2d8+0x1b8`, puis `0069dd68(inventaire, nom, 1)` ;
   - tout autre type : `0069dd68(inventaire, nom, 1)` ;
   - définition absente : même ajout avec 1, sous réserve de la mise à niveau
     `UP8_HomeTree2` (`006c7e08`).
6. `00727fdc` (si la fin virtuelle `+0xf0` rend non nul), `0073cff8`
   → `0065cf68` libère l'empreinte dans la grille, `0073b6c8(objet, 0)`, puis
   destruction de l'objet et `UI+0x710 = 0`.
7. Chaque objet de `DAT_019ac2d8+0x1de8` voit `+0x27c` remis à zéro, puis
   `00499c54` recalcule les bonus de décoration.
8. `006c6428(…, 0x2c, …)` et `(…, 0x2d, …)` (événements), `0083711c(0x5130…)`,
   et `004dee10` pour une route (`0x20002`) : raccords des routes restantes.

`0069dd68` ajoute `param_3` à l'entrée existante (`count += param_3`) ou crée
l'entrée du nom. L'inventaire est donc une liste ordonnée nom / quantité.

## 3. Portée dans le client

`Projection::put_away` (`movement.rs`) applique les points 5 à 8 : libération
de l'empreinte, entrée nom / quantité, retrait de l'objet et des horloges de
production, remise à zéro de l'habitat et de ses occupants, raccords des
routes. Le bonus de décoration n'a pas d'état à remettre à zéro : `bonus_for`
le recalcule à la demande.

Non reproduit, faute de source : le garde `IceAgePlayerVO +0x2b0`, les filtres
`006f7e3c` du tutoriel, la branche `type 3 / sous-type 9`, les événements
`006c6428` et `0083711c`, et l'écriture de `IceAgeInventory`. L'inventaire
reste en mémoire : le dessin d'un inventaire non vide dans P13 n'est pas
décodé (U067, U072).

Voir [64](64-ui-panneaux.md) pour la carte des panneaux, [254](254-deplacement-batiments.md)
pour le bouton voisin et [261](261-production-attractions.md) pour les fiches
9 et 10 de P7.

## 4. L'affichage dans P13 (onglet Inventaire)

`00494a90(UI, slot)` remplit les deux vecteurs de P13 depuis le gestionnaire
d'inventaire (`00642f60` → `0069eaac`) : `UI+0x1050` porte 12 clés
(`std::string`, 0x18 octets) et `UI+0x1068` 12 compteurs. L'entrée choisie
vient de l'objet sélectionné dans le monde (`004945ec` cherche `ani_sloth` ou
`deco_sign`) : le slot 2 reçoit la clé d'indice `uVar6`, les slots 3 à 11 les
suivantes (bornées à `local_88`, sautées si la clé est vide), les slots 0 et 1
les deux précédentes quand `uVar6 > 1`. Sans objet sélectionné (`uVar6 = 0`),
le premier objet occupe donc le **slot 2** et les slots 0 et 1 restent vides.
`0069dc4c` relit chaque clé pour écrire son compteur.

`61cda4(UI, slot, item, X, Y, largeur, état, 0)` (dépouillé dans le dump,
`FUN_0061cda4`, 518 lignes) dessine la carte, avec `(X, Y)` = centre du label
de slot (fiche `10 + 3k` de `19_013`, coordonnées absolues : `word[10] = 0` et
`word[11] = 1` n'y désigne aucun parent) :

| # | Élément | Source | Position |
|---|---|---|---|
| 1 | carte vide (`item == 0`) : `28_001` frame **8** | `6e1844("/28", 1)` | `(X, Y)` |
| 2 | fond de carte : `28_001` frame **5** | idem | `(X, Y)` |
| 3 | plateau : `28_000` frame **58** (59 si état 3/4) | `6e17c8` sur la fiche 12 | `(X + 1, Y + 89)` |
| 4 | image de l'objet | animal : `v12c`, anim `v12e + 2` ; sinon `sprite_id`, `anim`, pose `v136` | centre `(X, Y + iVar19)`, boîte 159 × 88 (fiche 8) |
| 5 | nom localisé (`item+0x18`) | police `0x520` = `1_000`, palette 1 | centre `(X − 3, Y − 105)`, largeur 175 |
| 6 | quantité `x%i` si compteur > 1 et `item+0x30 != 0` (hors habitat) | police `0x51a` = `1_000`, palette 1, alignement 10 | `(X + 21, Y + 46)` |
| 7 | `MessagePlace` | police `0x520`, palette 0, ombre (`542f48`), centré | `(X, Y + 86)`, largeur 144 |

`iVar19` vaut `max(0, hauteur mesurée du nom − 74)` (hauteur de la fiche 6) :
il est nul pour un nom d'une ligne. `543434` cadre l'image dans la boîte et la
centre (`param_12 & 1`).

Points restés hors du client : le défilement horizontal `UI+0x864`, la
sélection `uVar6` venue de l'objet du monde, la variante de palette 10 du monde
dino, l'alignement 10 de la quantité et les variantes `665f6c`/`6660c8`/`666220`
du mode HD (le client suit la règle de la boutique). Le clic sur une carte
(`498d84`, pose de l'objet : `4bcc38(0xd)`, `4da8c4`, `65d4f0`, `497fc8`,
`6f0a28`) est décodé mais pas encore relié.

## 5. Le bouton « Placer » d'une carte (`498d84`)

Le clic sur une carte de l'inventaire est lié par `005e0850` cas 0x0d aux
délégués `646334`…`64638c` → `498d84(UI, slot)`. Corps relu (402 lignes) :

1. parcourt l'arbre du gestionnaire (`0069dac4`) pour retrouver le rang de
   `UI+0x1050[slot]` et l'écrit en `UI+0x1150` ;
2. `0069e9c0` rend la clé ; clé vide → fin ;
3. garde du tutoriel `006f7e3c(world, 0, 0xd, 0xb | (rang−1)*3+0xe)` ;
4. entité sélectionnée `ani_sloth` ou définition absente → dialogue
   `MessageCannotUseCraftable` ;
5. sinon : `sfx_ui_confirm`, `004bcc38(0xd)` (ferme P13), point de pose au
   centre de l'écran (`DAT_0198695c >> 1`, `DAT_01986960 >> 1`) passé par
   `00497504`, objet créé par `00666b94` + `00714304`, case cherchée par
   `004da8c4` puis `0065d4f0`, `0073c23c`, `00497fc8` (mode pose),
   `0073b768`, `UI+0xa45 = 1`, `UI+0x468 = objet`, `0073e0a8` (nom),
   `006f0a28` (plante l'objet), et pour `item+0x30 == 2` la remise à zéro des
   `+0x27c` puis `00499c54`.

Le client réutilise son flux de pose de la boutique : la carte pose
`hud.order` (coût 0, `slot: 0`) et un drapeau `from_inventory` ;
`begin_purchase` appelle `Projection::preview_order` (`00497fc8`) et la
validation (`finish_placement`) fait `scene.take_inventory` — une unité
sort de l'inventaire. Une annulation laisse l'objet dans l'inventaire, alors
que le binaire a déjà planté l'objet (`006f0a28`) : c'est la seule différence
de séquence.

## 6. Onglet Collections (P21, `19_021`)

`005e0850` cas 0x15 envoie les fiches 39, 40 et 41 vers `005436e0(UI, 0..2,
X, Y, état)` ; `X, Y` sont le **centre** de la fiche (`fiche.x + fiche.w >> 1`)
et non son coin. `005436e0` découpe ensuite la grille avec les coordonnées
**brutes** de la fiche 42 (`73f004(gfx, 19, 131, 910, 312)`, sans le décalage
de panneau), dessine le fond `606` fiche 5 à `(X, Y)`, écrit le nom de la
collection centré en `X + (fiche19.x − fiche5.x) + fiche19.w/2` = `X − 5`… et
sa description à la même abscisse, puis appelle `0053fd04` pour le contenu :

- cases 6 à 9 : `X + fiche(6+j).x − fiche5.x` (soit +1, +184, +366, −183) et
  `Y + fiche(6+j).y − fiche5.y` (−35), moins 75 quand la collection compte
  trois animaux (`DAT_019860d0 × 75`) ;
- noms d'animaux : `X + (colonne − fiche5.x) + fiche21.x + fiche21.w/2` avec
  la colonne `0, 1, 2, −1` × `(fiche7.x − fiche6.x)` = 183 ;
- textes tracés depuis le **bord supérieur** de leur fiche (`53f500`,
  `542f48`), pas depuis son centre.

Le client suit ces trois points ; la seule incertitude restante est la
verticale exacte des textes, `53f500` n'ayant pas été dépouillé plus avant.


## 7. La famille revient avec l'habitat

`004de6e0` ajoute `0069dd68(inventaire, nom, *(short *)(objet + 0xec))` : la
quantité d'un habitat est son **nombre d'occupants**. `00494a90` la relit par
`0069dc4c` pour la carte, et `498d84` repose l'objet avec sa famille. Le
client conserve donc `Projection::residents` (la configuration des occupants)
pendant le rangement, marque l'habitat comme `residents` dans
`preview_order`, et `take_inventory` rend l'effet d'arrivée 7 pour deux
membres ou 1 pour un seul (`0070a524`, research/82 et 85) à l'instant de la
pose. La quantité entière d'un habitat quitte l'inventaire quand il est
reposé : il n'en reste pas un « demi-habitat ».
