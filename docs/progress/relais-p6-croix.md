# Relais `p6-croix` — croix de fermeture et contraste des textes de P6

Consigne : [`docs/prompts/relais-p6-croix.md`](../prompts/relais-p6-croix.md).
Note de recherche : [`research/117-p6-croix.md`](../../research/117-p6-croix.md).
Suite de [98](../../research/98-compagnon-p6.md) et du relais
[compagnon-p6](relais-compagnon-p6.md) (P1–P3 livrés). Aucune vérification
visuelle : le propriétaire juge l'écran.

Deux points, deux seulement : la croix de fermeture (fiche 0 de `19_006`) et la
couleur des textes de rendement et de temps restant (fiches 16 et 15).

## Résultat par point

- **Croix — quelle frame, quelle échelle** : la croix est la **fiche 0**
  (`id 12`, `(627, 321)`, sprite 200 → `28_000`, frame **49**, bouton
  `+0x12 = 1`). La frame 49 pose un `FillRect` rouge opaque 36×36 en
  `(-18, -18)` plus le X (image 19×17 en `(-9, -8)`) : boîte de dessin
  `609..645 × 303..339`. **Échelle 1,0 confirmée** : dans `006e1844`, seule
  l'entrée 2 du chemin `/28` reçoit 1,33 (`00543434`/`00795324`) ; le sprite
  200 est l'entrée 0, le fond (202) l'entrée 2 que le client dessine déjà à
  1,33 (`HD`). Pas de facteur oublié ici, contrairement au 2,0 des marcheurs
  ([107](../../research/107-v1-taille.md)).
- **Croix — superposition** : la boucle `0055e500` dessine les fiches par
  **indice croissant**. La croix (fiche 0) passe donc **avant** le fond
  (fiche 1), dont le coin haut-droit a une découpe transparente de 33×32 en
  coordonnées de fiche qui masque les 3 px de débordement du carré rouge. Le
  client la dessinait `[3, 4, 7, 0]` après le fond : elle recouvrait le bord du
  panneau. Ordre corrigé en `[0, 1, 3, 4, 7]` (`FICHE_ORDER`).
- **Croix — zone cliquable** : fiche bouton sans zone tactile explicite
  (`+0x1a = +0x1c = 0`) → rectangle de la frame, soit exactement le carré
  dessiné. `hit()` couvre maintenant les fiches 3 et 0 (`BUTTON_FICHES`,
  `fiche_hit`). **Le clic n'a pas encore d'action** : la commande associée n'est
  pas décodée et le gestionnaire d'étapes vit dans `loading/hud.rs`, hors lot.
- **Textes 15 et 16 — couleur** : `00542f48(UI, police, palette, …)` tire sa
  couleur de la palette de `0053f910` ; `005733e4` (fiche 15) et le gabarit
  `0059f608` (fiche 16) passent `csel 10 / 1` selon `UI+0x11fe8` → **palette 1**
  sur le profil standard = `(34, 150, 201)` (`0x3e088889 / 0x3f169697 /
  0x3f49c9ca`). Le client peignait en blanc sur le **bandeau blanc opaque** du
  bas du panneau : d'où l'absence de contraste. `LABEL_TINT` porte désormais
  cette couleur pour le rendement, le temps et le « Prêt ».
- **Textes 15 et 16 — police** : le binaire utilise `0x51f` (titre `0x520`,
  HUD `0x51b`). La correspondance identifiant → fichier du cache reste non
  établie (`UNKNOWNS` proposée) : **aucun changement de police**, le client
  garde `1_005` (`hud.labels`). Le titre reste blanc : son appel `00542f48`
  utilise la palette 0 (image `0x4a1858`).
- **Calque** : les textes sont dessinés après le fond et les contrôles, donc
  au-dessus — conforme à la boucle `0055e500` (fiches 10 à 18 après la 1).

## Fichiers modifiés

- `crates/reborn-app/src/loading/companion.rs` : `FICHE_ORDER`,
  `BUTTON_FICHES`, `LABEL_TINT`, `fiche_hit`, `text_layer_tinted`, couleur des
  textes 15/16/« Prêt », ordre de dessin, trois tests.
- `research/117-p6-croix.md` (nouveau).
- ce fichier.

## Commandes lancées

```bash
cargo test --locked -p reborn-app companion::
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=35 \
  ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Le lancement diagnostic termine sur `35 frames` sans message
« écran de chargement : ressources absentes du cache » : `Panel::load` charge
toujours `28_000`, `28_002`, `28_004` et les icônes 182/183.
`cargo test -p reborn-app companion::` : 8 réussis. `./dev check` : vert.

Outils : `python3 tools/cases.py --addr …` (0054313c, 0055e500, 006e17c8,
006e1844, 0053f910, 00542f48) et `llvm-objdump` sur `libiceage.so` (copie
temporaire sous `/tmp`, hors dépôt) pour les cibles non découpées par le projet
d'analyse (`005733e4`, `00572dbc`, `0059f608`) — aucune session Ghidra.

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : le propriétaire juge l'écran (croix dans sa
  découpe, texte du temps et du rendement lisibles sur le bandeau).
- Le clic sur la croix ne fait rien pour l'instant (voir plus haut).
- La **fiche 19** (`id 104`, image 86×104 en `(263, 430)`, `+0x14 = 1`) et la
  **fiche 2** (`id 99`, frame 57, variante appuyée du bouton 3) sont visibles
  dans `19_006` et parcourues par `0055e500` mais toujours pas dessinées. Hors
  périmètre de ce lot ; à traiter séparément.
- Les libellés 17/18 (`MessageContextButtonMove` / `PutAway`) et le titre
  gardent la couleur blanche : leurs appels `00542f48` n'ont pas été relevés
  dans ce lot.

## UNKNOWNS proposées pour l'intégrateur

- **Police `0x51f` / `0x520` / `0x51b` → fichier d'atlas** (`1_000`, `1_005`…)
  non établie : `UI+0x1cf8` est rempli hors du dump (déjà ouvert au §12.7 de
  [66](../../research/66-panneau-ui.md)). Le client conserve `1_005` pour les
  textes de P6 ; seule la couleur est sourcée dans ce lot.
- **Commande de la croix de fermeture de P6** (fiche 0, `+0x12 = 1`) : le
  gestionnaire de bouton associé n'est pas décodé ; la zone cliquable est posée
  mais ne déclenche encore aucune action.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Après la pose de l'habitat puis le clic sur son habitat, le panneau P6 doit
montrer la croix rouge insérée dans le coin haut-droit du panneau (masquée par
son bord), le rendement `+50` et le temps restant en bleu `(34, 150, 201)` sur
le bandeau blanc. Aucun résultat n'est déclaré validé : seul le propriétaire
tranche.
