# Relais `production-prete` — pastille « production prête » de l'habitat

Consigne : [`docs/prompts/relais-production-prete.md`](../prompts/relais-production-prete.md).
Note de recherche : [`research/130-production-prete.md`](../../research/130-production-prete.md).
Aucune vérification visuelle (consigne) : le propriétaire juge l'écran.

Le retour du propriétaire : « Après le temps de production, il y a
normalement l'icône de pièce au-dessus de l'habitat ou de l'attraction qui
indique que la production est prête — là elle n'y est pas dans notre copie. »

## Résultat

La pastille **n'est pas** l'icône 182 de `24_000`. C'est l'animation `0x2e` de
`24_004`, la planche de la bulle de quête : bulle (module 221) et pièce d'or
(module 79), image 185, bornes `(−29, −30, 60 × 61)`, échelle 1,0.

- **Condition** : `0070f1f4` rend 2 quand `0073dba0` (temps restant) n'a plus de
  milliseconde et que `+0x2c5` est nul ; `0070fd9c` lève alors `+0x2a6` et pose
  l'animation `0x2e`. État 1 (production en cours) → `+0x2a6 = 0`, rien n'est
  dessiné. Les états 3, 4 et 5 (occupants, drapeaux `UI+0x4c0+0x362/0x363`,
  tables `00670618` / `00670738`) sortent du profil neuf.
- **Où** : `0070d28c` (slot `+0x80`) pose `y = y_projeté + DAT_019ac320 × zoom ×
  [objet+0x350]`, `x = x_projeté`, échelle 1,0, alpha 255. Le point est celui de
  `0073c1b0`, c'est-à-dire le pivot du corps (`0073c23c`).
- **Superposition** : `00551f60` appelle `+0x60` (corps) puis `+0x80`
  (pastille) du même élément : elle reste **dans la liste triée**, à la
  profondeur de l'habitat, et un marcheur placé devant passe par-dessus.
- **État inverse** : pendant la production la pastille est absente, et le
  drapeau est remis à zéro dès que l'animation du sprite vaut `0x5e` ou `0x41`
  et qu'elle est finie.

## Fichiers modifiés

- `crates/reborn-app/src/loading/village.rs` : `BADGE_ANIMATION`,
  `badge_frame` (fonction pure), `Residents::production_ms` (`ints[0]` de
  `21_001`), poussée de la pastille dans `draw` après le corps et les occupants
  de l'habitat, test `the_ready_badge_only_exists_when_production_is_over`.
- `research/130-production-prete.md`
- ce fichier

`24_004` était déjà chargée sous `quest::SHEET_KEY` : aucun chargement ajouté.
Le diff reste minimal dans `village.rs` (le lot `v1-positions` y touche aussi).

## Commandes lancées

```bash
python3 tools/cases.py --addr 0x70fd9c --show --lines 200
python3 tools/cases.py --addr 0x70e2fc --show --lines 120
python3 tools/cases.py --addr 0x70fa8c --show --lines 140
/usr/bin/llvm-objdump -d --start-address=0x60d28c --stop-address=0x60d3fc \
  /tmp/prete-so/lib/arm64-v8a/libiceage.so     # 0070d28c, slot +0x80
cargo test --locked -p reborn-app loading::village
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=35 \
  ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Le lancement diagnostic termine sur `35 frames` sans message d'erreur :
`24_004` est chargée, l'animation `0x2e` et son image 185 existent.
`./dev check` : vert.

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : le propriétaire juge l'écran avec
  `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
- **Le décalage vertical `[objet+0x350]` n'est pas reproduit** (voir ci-dessous) :
  la pastille est posée sur le pivot de l'habitat, donc plus bas que dans
  l'original si l'étiquette de nom mesurée par `0070bdd0` est haute.
- Les états 3, 4 et 5 de `0070e2fc` (habitations à plusieurs occupants,
  drapeaux `UI+0x4c0+0x362/0x363`, animations 0x2f / 0x82 / 0x83) ne sont pas
  atteignables sur le profil neuf : seule l'animation `0x2e` est câblée.
- Le monde dino (`UI+0x11fe8 ≠ 0`, animations `0x82` / `0x83`) n'est pas câblé.
- Le fondu `UI+0xacd` de `0070d28c` (alpha modulé par `UI+0xcc0`) n'est pas
  reproduit ; la pastille est opaque.
- Aucun test de clic : `0070d28c` n'arme pas de rectangle cliquable (le ramassage
  passe par `0070df88`, hors de ce lot).

## UNKNOWNS proposées pour l'intégrateur

- **Décalage vertical de la pastille** : `0070d28c` ajoute
  `DAT_019ac320 × UI+0x11e50 × [objet+0x350]`, où `+0x350` est la hauteur de
  l'étiquette de nom mesurée par `0070bdd0` (police de la définition par
  `006660c8`, glyphes `00665f6c` / `00666220`, métriques `0078b8e8`). Le client
  ne dessine pas cette étiquette et ne calcule pas ses métriques : le terme est
  laissé à zéro plutôt que d'inventer une hauteur. À trancher quand l'étiquette
  de nom des objets sera elle-même reproduite.
- **Pastille des objets de `start.data`** : la classe `01933b30` l'affiche pour
  tout objet dont l'état vaut 2 ; le client ne modélise l'horloge de production
  que pour l'habitat posé au tutoriel (`p6_clock::placement_start`), l'origine
  `objet+8` des autres bâtiments venant de la sauvegarde d'origine.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Pendant la production, aucune pastille au-dessus de l'habitat. Quand le
décompte de P6 est à zéro (« Prêt »), une bulle bleue avec une pièce d'or
apparaît sur le point de pose de l'habitat, à sa profondeur dans la liste triée
(un marcheur passé devant la recouvre). Aucun résultat n'est déclaré validé :
seul le propriétaire tranche.
