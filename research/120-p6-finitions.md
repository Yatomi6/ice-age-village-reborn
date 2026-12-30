# 120 — P6 : teinte des icônes inline et zone cliquable de la croix

Suite de [117](117-p6-croix.md) et [98](98-compagnon-p6.md). Deux points du
retour du propriétaire (essai du 30 décembre) : « les images à côté de la pièce
d'or et de l'horloge sont aussi en bleu » et « la croix est mieux mais pas
encore parfaite ». Aucune capture : toutes les valeurs viennent de l'APK, du
`libiceage.so` d'origine (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`,
désassemblé par `llvm-objdump`, hors dépôt) et de la table `19_006` du cache
privé (`/var/tmp/reborn-p55.qVWSpREh`). Adresses Ghidra (base d'image
`0x100000`), l'adresse image est `Ghidra - 0x100000`.

## 1. L'icône inline garde les couleurs de son sprite

### Où les deux couleurs sont prises

La fiche 16 (`00572dbc`, gabarit `0059f608`) et la fiche 15 (`005733e4`) tirent
leurs textes de `00542f48(UI, police, palette, texte, x, y, alignement, alpha)`,
qui fait deux passes : ombre noire à un tiers de l'alpha (`0078e550(0, 0, 0,
police)`, texte à `x+1, y+1`), puis couleur de palette (`0053f910`) et texte.
`0053f910` écrit cette couleur par `0078e550(r, g, b, objet)`, c'est-à-dire
**dans l'objet police** `*(UI + 0x1cf8) + id * 8` (`+0x248` = r, `+0x24c` = g,
`+0x250` = b, `+0x31a` = 1 ; `0x68e554`).

Le texte contient `\[182]` / `\[183]`. Le parseur est dans le moteur de texte
`00791230` (appelé par `00792cf8`, lui-même appelé par `00542f48`) :

| Adresse | Rôle |
|---|---|
| `0x6913f4` | `cmp w8, #0x5c` : détection de `\` |
| `0x69148c` | `cmp w8, #0x5b` : `[` → drapeau « entre crochets » (`w27`) |
| `0x6915b4` | copie jusqu'à `]` puis `XP_API_ATOI` (`0x6915dc`) = numéro d'icône |
| `0x69166c`, `0x691810` | `006e1844(gestionnaire, "/24", 0)` : atlas **`24_000`** (chaîne à `0x155c6d1`) |
| `0x691690` / `0x6917b8` | largeur de l'icône dans l'atlas (index `numéro * 4 + 3`) |
| `0x691858` | `0078bf88(atlas, texture, numéro, …)` = blit |

`0078bf88` ne prend **aucune couleur** : il relaie vers `0078c64c` → `0x68c814`,
qui lit la teinte **dans l'objet passé en premier argument**
(`ldr s1, [x19, #0x248]`, `[x19, #0x24c]`, `[x19, #0x250]` à `0x68cb0c`).

Pour le texte, cet objet est l'objet police (couleur de palette) ; pour
l'icône, c'est l'objet de l'atlas `/24` obtenu par `006e1844`. `0053f910` ne
touche jamais cet objet : l'icône est donc blittée avec la teinte par défaut de
l'atlas, blanc `(1, 1, 1)`, celle qui sert aussi aux sprites des fiches
(`0054313c` → `0078bf34` → le même `0078bf88`/`0078c64c` sur les atlas `/28`,
déjà corrects à l'écran). Aucune branche `csel` ni un `0053f910` ne
s'intercale entre le blit de l'icône et celui du texte : les deux passes de
`00542f48` (ombre à `alpha/3` puis texte) redessinent l'icône **dans ses
propres couleurs**, la première à un tiers d'alpha et décalée d'un pixel.

Conséquence : la palette 1 `(34, 150, 201)` ne s'applique qu'au **texte** ;
l'icône 182 (`24_000`) et l'icône 183 (`MessageContextButtonTimer`) gardent
leurs couleurs d'origine.

### Correctif

`crates/reborn-app/src/loading/companion.rs` : nouvelle constante
`ICON_TINT = [1.; 3]` utilisée pour l'icône dans `icon_text` ; le texte garde
`tint` (noir en ombre, `LABEL_TINT` en passe principale). Test
`inline_icons_keep_their_own_colors`.

## 2. Zone cliquable de la croix : `627..663 × 321..357`

### Ce que dessine le moteur

Dans la boucle de panneau `0055e500` (vaddr `0x45e500`), la branche type 1
(`0x45e760`) appelle `0054313c(UI, …, table, fiche, drapeau, accent_x,
accent_y, …)`. Pour la table 96 (`19_006`), l'appelant `0x4f7138` passe
`accent_x = accent_y = 0`. `0054313c` blitte la frame à
`(fiche.x + accent_x, fiche.y + accent_y)` : la croix (fiche 0, frame 49 de
`28_000`) est donc dessinée à `(627, 321)`, et ses modules — `FillRect` 36×36 en
`(-18, -18)` et le X 19×17 en `(-9, -8)` — la placent sur
`609..645 × 303..339`. Échelle 1,0 (`+0x38 = 0`, aucun facteur d'écran) et
**aucun `axis_shift`** : `00543434` est la routine de cadrage de la vignette
(fiche 14), pas des fiches type 1.

### Ce que teste le moteur

C'est `0055e1c8(UI, table)` qui construit les zones tactiles : pour chaque
fiche de type 1 dont `+0x12 > 0` (bouton) il crée un objet (0xd0 octets,
`00663e04`) et lui donne un rectangle :

1. `0078bbfc(reader, frame)` = nombre de sous-rectangles de la frame
   (`psVar1[1] - psVar1[0]` sur la table `+0x200`) ;
2. **s'il y en a** : `0078baac(reader, frame, 0, &rect, 0)` donne le rectangle 0
   (table des rects `+0xb0` / `+0x1f8`, multiplié par l'échelle de feuille
   `+0x254`), posé à `(rect.x + fiche.x, rect.y + fiche.y)`, taille
   `rect.w × rect.h` ;
3. **sinon** : `0078b830` / `0078b868` (largeur, hauteur de la frame, table
   `+0xa0`/`+0x58`) et position `(fiche.x, fiche.y)` — **sans** le décalage des
   bounds.

Pour la croix (frame 49 de `28_000`, `rect_count = 0`) c'est le cas 3 :
rectangle **`627..663 × 321..357`**, soit le carré décalé de `(18, 18)` par
rapport au carré dessiné. C'est une singularité de l'original que le client
doit reproduire pour être 1:1 : le clic ne tombe juste que dans le quart
`627..645 × 321..339`.

Le bouton « déplacer » (fiche 3, frame 48) a un sous-rectangle : ses rects
sont `(2, -1, 308, 84)` alors que ses bounds sont `(0, 0, 314, 87)` → zone
`319..627 × 395..479`.

### Correctif

`fiche_hit(origin, bounds, rect, p)` prend maintenant le premier sous-rectangle
de la frame (index cumulé des `rect_count` précédents) et applique la règle
ci-dessus. Tests : `cross_hit_zone_follows_the_button_rect_rule` (croix et
bouton « déplacer »).

## 3. Ce qui reste ouvert

- **Action du clic sur la croix** : la zone est posée, la commande associée
  n'est toujours pas décodée (le test d'appui vit hors de ce lot).
- **Fiche 2 et fiche 19** de `19_006` : toujours non dessinées (voir 117).
- **Aucune vérification visuelle** : le propriétaire juge l'écran.

## 4. Sources des valeurs

| Valeur | Source |
|---|---|
| `19_006` fiche 0 : type 1, id 12, `(627, 321)`, sprite 200, frame 49, bouton | table `19_006` du cache, `+0x12 = 1` |
| frame 49 de `28_000` : `FillRect 0xffdc0000` 36×36 en `(-18, -18)`, image 19×17 en `(-9, -8)`, bounds `(-18, -18, 36, 36)` | `28_000.bin` |
| position de dessin = `fiche.x/y` + accents (0) | `0054313c`, `0055e500` (`0x45e760`), `0x4f7138` |
| zone tactile = rect 0 sinon (fiche + w/h de frame) | `0055e1c8`, `0078baac`, `0078bbfc`, `0078b830`, `0078b868` |
| icône inline = atlas `/24` (`24_000`), couleur de l'atlas | `00791230` (`0x69166c`, `0x691858`), `0078c64c` (`0x68cb0c` → `+0x248`) |
| palette 1 des textes = `(34, 150, 201)` | `0053f910` cas 1, `0078e550` |
