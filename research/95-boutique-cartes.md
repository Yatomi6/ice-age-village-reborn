# 95 — Boutique P19 : catégories, catalogue, soldes, information

Lot `boutique-cartes`, écarts **B1, B2, B3, B5, B6** du relevé
[`ecarts-tutoriel.md`](../docs/progress/ecarts-tutoriel.md).
Adresses Ghidra du fichier ARM64 (`libiceage.so`, base d'image `0x100000`),
relevées sur une copie privée du projet Ghidra (`/tmp/ghidra_proj_shop`) en
lecture seule (`analyzeHeadless -readOnly`, scripts `tools/ghidra`).
Aucune capture d'une version modifiée n'est utilisée comme source de valeur.

## B1 — Liste active des catégories

`FUN_004cff30` remplit le vecteur `UI+0x10b0` (catégories affichables). Chaque
entrée est un couple de deux mots de 32 bits `(index visuel, identifiant)` :

| Cas du `switch` | Entrée écrite (`+0` / `+4`) | Condition |
|---|---|---|
| 0 | `-1` / `-1` | repère initial, jamais affiché |
| 1 | `2` / `8` | seulement si la liste d'offres `UI+0xff0..+0xff8` n'est pas vide ; sinon l'entrée est abandonnée avant l'ajout |
| 2 | `3` / `0` | — |
| 3 | `4` / `1` | — |
| 4 | `0` / `2` | — |
| 5 | `5` / `10` | — |
| 6 | `1` / `7` | — |

L'ordre de la liste est donc `8, 0, 1, 2, 10, 7` avec offres, et
`0, 1, 2, 10, 7` sans. `FUN_0049437c` compare l'identifiant de catégorie au
mot `+4` des entrées (adresses `004943f8`–`00494414`) et saute la sélection
au premier `-1` rencontré dans le défilement (`005540c4`, cas `0x92`, lignes
`0055d1e8`–`0055d320`). `FUN_005f75ac` construit la fenêtre glissante
`UI+0x10c8` de sept entrées autour de l'entrée courante (`UI+0x1148`).
Le panneau terminé affiche ces catégories dans la colonne de gauche.

La table de saut `016587c0`, indexée par `catégorie + 1` (`00494450`–
`00494464`), et les cibles `00494468` à `004944bc` donnent l'index visuel
`UI+0x11f20` et la frame `w9` :

| Catégorie | Index visuel | Frame |
|---|---|---|
| 0 Animaux | 3 | `0x22` |
| 1 Attractions | 4 | `0x23` |
| 2 Décorations | 0 | `0x24` |
| 7 Spécial | 1 | `0x25` |
| 8 Nouveautés | 2 | `0x21` |
| 10 Amis | 5 | `0x26` |
| 11 Habitats | 6 | `0x22` |
| 12 Football | 7 | `0x21` |

### Libellés

`005a1b2c` traduit l'index visuel par `0053242c` → `0072f03c` : la clé est
cherchée dans un vecteur global dont l'indice est cet index. Les neuf
premières clés de `22.pak_xxx` (FR et EN) sont, dans l'ordre,
`Mainstore_category_decoration` (0), `_special` (1), `_new` (2), `_animals`
(3), `_fun` (4), `_social` (5), `_habitat` (6), `_holiday` (7), `_vip` (8).
L'indice 3 = `Mainstore_category_animals` est confirmé par
[92](92-boutique.md) ; les autres correspondent aussi aux catégories
retrouvées par `004951e8` (types 0 à 4) : Animaux, Attractions, Décorations,
Habitats.

Les six libellés affichés pour le tutoriel (offres présentes) sont donc, de
haut en bas : **Nouveautés, Animaux, Attractions, Décorations, Amis, Spécial**
(`Mainstore_category_new`, `_animals`, `_fun`, `_decoration`, `_social`,
`_special`).

### Rendu

Les six fiches texte `84` à `89` de `19_019` (type `7`, `x = 30`, largeur
`188`, hauteur `55`, `y` = 158, 247, 336, 425, 516, 603, parent `95`)
portent ces libellés. Le code les centre avec la police de l'écran comme la
fiche `173` (`005a1bcc`–`005a1c0c`, alignement 3, largeur bornée à la fiche).
La mise en œuvre est dans `crates/reborn-core/src/shop.rs` (liste dérivée,
testée) et `crates/reborn-app/src/loading/market.rs` (six libellés).
**Non décodé** : l'état visuel de l'onglet sélectionné (frame `w9` écrite dans
l'objet texte en `004944f8`–`00494504`) et le défilement au glissement.

## B2 — Catalogue filtré et paginé

`FUN_005f1edc` construit la page courante : 12 emplacements
`UI+0x1008[0..12]` remplis depuis la liste `UI+0xff0..+0xff8`, avec
`UI+0x1150 = curseur`, décalage `-3` (ou `-2` pour la catégorie 12) et saut
d'un emplacement quand `00608c08(modèle, offre)` est vrai. Une page peut donc
montrer jusqu'à douze fiches, pas une seule.

`FUN_006aea64` est le filtre/tri de la liste : il lit la liste d'objets, teste
la visibilité (`+0x6b`), le niveau (`*(short *)(carte+100)` comparé à
`*(int *)(*(global+0x4c0)+0x280)`), la présence dans la liste des clés
`+0x67`, les prix `+0x34`/`+0x48` par `006ae924`/`006ae9c4`, et réordonne
selon la liste `+0x78`. Sa décompilation complète dépasse le cadre de ce lot
et la branche `006afecc` citée par [83](83-p19.md) n'est pas une fonction
séparée (aucun début de fonction Ghidra à cette adresse).

La fonction de dessin des fiches `005faf64` (29 132 octets) échoue à la
décompilation (`decompile failed`, délai 120 s) et aucune autre export ne la
couvre. Le contenu exact de la page pour le profil neuf reste donc **non
établi** : aucun code n'est ajouté pour B2 et une entrée `UNKNOWNS` est
proposée dans [le relais](../docs/progress/relais-boutique-cartes.md).

## B3 — Soldes de la barre supérieure

Le portefeuille du profil neuf est initialisé par `FUN_0080834c` :
`00808484(0xbf599d9d)` → case 0 = `5000`, `00808484(0x899d9d9d)` → case 1 =
`20` ([82](82-file-habitat-animal.md)). `FUN_008085cc` applique un delta signé
et borne le solde à `0x7ff89ec0` (`00808628`–`008086c4`).

La barre supérieure de la boutique est la fiche `134` de `19_019` : sprite
`24_004` frame `444`, bornes `(-316, 0, 637, 57)`, modules de fond
`637 × 57` et deux symboles (pièce `38 × 39` en `-309, 8` ; cendre
`32 × 38` en `-48, 7`). Les fiches `135` à `137` sont trois boutons
`24_004` frame `45` (`33 × 34`) en `x = 444, 645, 832`, `y = 23`. Les
lecteurs de texte de ces soldes ne sont pas encore identifiés parmi les
appelants de `00730534` (formateur de montant) : aucun nombre n'est dessiné
tant que la branche n'est pas établie, et `005e0850`/`005540c4` (U029)
conditionnent toujours la barre complète. Proposition `UNKNOWNS` dans le
relais.

## B5 — Point d'exclamation sur le bouton d'information

Le bouton d'information de la fiche cible est la fiche `36` : sprite `200`
(`28_000`) frame `76` (cercle vert contenant le glyphe « i », module 171),
état appuyé `77` (`00609050`, cas `3` de `00608cb8`). La branche d'appui
`004db4c0` cas 3 sélectionne `0x1f` ou `0x24` selon
`*(int *)(objet+0x5c) == 0` et borne la zone dans la fiche `145` avec
`UI+848 = 50`. `004db9fc` initialise `UI+0x1140` à `-1` et l'appui écrit `3`.

Aucune écriture conditionnelle de marqueur (point d'exclamation) n'a été
trouvée dans les fonctions disponibles : `005faf64` n'a pas pu être
décompilée et la condition d'affichage du marqueur reste **inconnue**.
Aucun sprite ni coordonnée n'est inventé pour B5.

## B6 — Retournement de la carte et statistiques

Le chemin d'appui est `00646124` → `004db41c` → `004db4c0`, qui sélectionne
la frame `77` (`00609050`, cas `3`, `+1140 = 3`). Le relâchement passe par
`004db824` : hors filtre (P19/32 du tutoriel est filtré par
`006fb244`–`006fb254`), il choisit une animation du lecteur `+1110`, puis
`005faecc` attend la fin avant de recopier `+fa8` dans `+fc0` (`+fa8` vaut
`2` quand la clé du modèle est dans la liste `+f90`). Le verso (textes et
champs de statistiques) n'est décodé par aucune note ni par les fonctions
disponibles ; le retournement et le contenu du verso restent **non établis**.
Aucun code n'est ajouté pour B6.

## Contrôles

- `cargo test -p reborn-core shop` : liste active et libellés (2 tests).
- `cargo build -p reborn-app` : cohérent.
- `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh`
  lancé 8 s sur la session locale : la boutique se charge sans message
  d'absence de ressource. La composition visuelle n'a pas pu être capturée
  (pas de Xvfb sur cette machine, fenêtre non listée par `hyprctl clients`).
