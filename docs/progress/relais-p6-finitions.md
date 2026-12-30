# Relais `p6-finitions` — icônes de P6 et zone cliquable de la croix

Consigne : [`docs/prompts/relais-p6-finitions.md`](../prompts/relais-p6-finitions.md).
Note de recherche : [`research/120-p6-finitions.md`](../../research/120-p6-finitions.md).
Suite de [117](../../research/117-p6-croix.md) et
[98](../../research/98-compagnon-p6.md). Aucune vérification visuelle : le
propriétaire juge l'écran.

Deux points, deux seulement : la teinte des icônes de rendement et de temps
restant, et la géométrie / zone cliquable de la croix.

## Résultat par point

- **Icônes en bleu — cause trouvée** : la couleur d'un texte vient de
  `0053f910` → `0078e550(r, g, b, objet)`, qui n'écrit que dans **l'objet police**
  (`*(UI + 0x1cf8) + id * 8`, champs `+0x248/+0x24c/+0x250`). L'icône inline
  (`\[182]`, `\[183]`) est parsée par le moteur de texte `00791230`
  (`cmp #0x5b`, copie jusqu'à `]`, `XP_API_ATOI`), chargée par
  `006e1844(…, "/24", 0)` — l'atlas **`24_000`** — et blittée par `0078bf88`,
  qui **ne prend aucun argument de couleur** : la teinte est lue dans l'objet
  atlas (`0078c64c`, `ldr s?, [x19, #0x248]`). L'atlas garde donc sa teinte
  par défaut (blanc), la même que celle des sprites des fiches (`/28`).
  **Correctif** : `ICON_TINT = [1.; 3]` pour l'icône dans `icon_text`, le texte
  garde l'ombre noire et `LABEL_TINT`. Les deux passes de `00542f48` (ombre à
  `alpha/3`, puis texte) redessinent l'icône dans ses propres couleurs.
- **Croix — géométrie confirmée** : fiche 0 de `19_006` (type 1, id 12,
  `(627, 321)`, sprite 200, frame 49, parent 96, bouton `+0x12 = 1`), frame 49
  de `28_000` (`FillRect` opaque 36×36 en `(-18, -18)` + X 19×17 en `(-9, -8)`,
  bounds `(-18, -18, 36, 36)`). La boucle `0055e500` (branche type 1 à
  `0x45e760`) passe les accents de l'appelant (`0x4f7138` : 0, 0) et
  `0054313c` dessine à `fiche.x/y` : le carré est sur `609..645 × 303..339`,
  échelle 1,0 (`+0x38 = 0`). **Aucun `axis_shift`** : `00543434` est la routine
  de cadrage de la vignette (fiche 14), pas des fiches type 1.
- **Croix — zone cliquable corrigée** : `0055e1c8` construit les zones des
  fiches bouton. Si la frame a des sous-rectangles (`0078bbfc` > 0), la zone est
  le rectangle 0 (`0078baac`) décalé à l'origine de la fiche ; **sinon**
  (`0078b830` / `0078b868`) c'est la taille de la frame **sans décalage**. La
  croix (frame 49, `rect_count = 0`) est donc cliquable sur
  **`627..663 × 321..357`**, décalée de `(18, 18)` par rapport au carré
  dessiné : le client testait le carré lui-même. Le bouton « déplacer »
  (frame 48, rect 0 `(2, -1, 308, 84)`) passe de `317..631 × 396..483` à
  `319..627 × 395..479`.

## Fichiers modifiés

- `crates/reborn-app/src/loading/companion.rs` : `ICON_TINT`, teinte de l'icône
  dans `icon_text`, règle de `fiche_hit` (rect 0 ou taille de frame), `hit()`
  qui lit le premier sous-rectangle ; tests `inline_icons_keep_their_own_colors`
  et `cross_hit_zone_follows_the_button_rect_rule` (l'ancien
  `cross_hit_zone_matches_the_drawn_square` disparaît : sa règle était fausse).
- `research/120-p6-finitions.md` (nouveau).
- ce fichier.

## Commandes lancées

```bash
cargo test --locked -p reborn-app companion::
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=35 \
  ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

`cargo test -p reborn-app companion::` : 9 réussis. Le lancement diagnostic
termine sur `35 frames` sans message d'écran de chargement manquant.

Outils : `tools/cases.py --addr …` pour `0054313c`, `0055e500`, `0055e1c8`,
`00543434`, `0053f910`, `0078baac`, `0078bbfc`, `0078b830`, `0078b868`,
`0078c64c` ; `llvm-objdump` sur `libiceage.so` (copie temporaire sous `/tmp`,
hors dépôt) pour les cibles hors dump (`0059f608`/`005ae918` dans `0055e820`,
`00791230`, `006e1844`). Tables du cache privé relues pour `19_006` et
`28_000` (frames 47 à 49). Aucune session Ghidra.

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : le propriétaire juge l'écran (pièce d'or et
  horloge rendues dans leurs couleurs d'origine, croix cliquable).
- Le clic sur la croix ne déclenche toujours aucune action (commande non
  décodée, `UNKNOWNS`).
- Fiches 2 et 19 de `19_006` toujours non dessinées (hors lot).

## UNKNOWNS proposées pour l'intégrateur

- **Commande de la croix de fermeture de P6** (fiche 0, `+0x12 = 1`) : zone
  tactile posée à la bonne place, gestionnaire du clic non décodé.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Après la pose de l'habitat puis le clic sur son habitat, les icônes 182 et 183
doivent retrouver leurs couleurs d'origine (seuls les textes restent bleus) et
la croix doit répondre au clic en bas à droite de son carré. Aucun résultat
n'est déclaré validé : seul le propriétaire tranche.
