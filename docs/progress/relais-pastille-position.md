# Relais `pastille-position` — position de la pastille « production prête »

Consigne : [`docs/prompts/relais-pastille-position.md`](../prompts/relais-pastille-position.md).
Note de recherche : [`research/149-pastille-position.md`](../../research/149-pastille-position.md).
Aucune vérification visuelle (consigne) : le propriétaire juge l'écran.

Retour du propriétaire (essai du 30 décembre) : « la pastille n'est pas bien
positionnée ».

## Résultat

La pastille était **34 px trop bas**. `0070fd9c` pose l'**animation** `0x2e`
de `24_004` (`0085664c`), pas une image fixe : `00856964` ajoute à la position
du sprite le déplacement de l'aframe courante (`0078bdb4`, pivot nul,
`research/32`). L'aframe 157 de l'animation `0x2e` porte `(0, −34)` — comme
l'aframe 158 de `0x2f` — et la bulle monte donc de 34 px. Le lot 130 lisait
l'image de l'aframe mais jetait son déplacement.

Les cinq questions de la consigne :

1. **`[objet+0x350]`** : un seul écrivain, `0070bdd0`, en fin de fonction,
   sous `if (*(long *)(param_1 + 0x128) != 0)` ; c'est la **hauteur mesurée de
   l'étiquette de nom** (police `006660c8`, glyphes `00665f6c` / `00666220`,
   métriques signées `0078b8e8`, rectangle `0078baac`). Sa valeur pour un
   habitat du profil neuf n'est pas déductible du dump : la police de
   l'étiquette et ses tables de métriques ne sont pas dans le cache local.
   **Non reproduit**, proposition d'`UNKNOWNS` ci-dessous.
2. **Signe et facteur** : `fadd s1, s9, s0`, sans négation → **plus**, donc
   vers le bas (l'axe `y` écran croît vers le bas). `DAT_019ac320 × zoom` est
   bien dans le produit (`fmul` enchaînés à `60d348` / `60d34c`) ; `DAT_019ac320`
   recopie l'échelle du monde (`*(float *)(param_1 + 0x8c8)`).
3. **Point de référence** : `0073c1b0` projette `+0x240/+0x244` par `00869bcc`
   et `0071025c` (corps, slot `+0x60`) appelle la même fonction : la pastille
   et le corps ont le même point, celui de `screen(obj.world, …)`.
4. **Bornes `(−29, −30)`** : ce sont les décalages des fmodules (bulle 221 en
   `−29, −30`, pièce 79 en `−18, −19`) — la boîte de la bulle, pas un décalage
   à appliquer. Aucun décalage constant de 29/30 px.
5. **Échelle** : `fmov s0, #1.0` puis `008565e4` → 1,0, sans le zoom de la
   caméra ni `004c78b8` (0,5, marcheurs). Facteur de `24_004` = 1,0
   (`quest::SCALE`, `Sheet::named(cache, "24_004", 1.)`).

## Fichiers modifiés

- `crates/reborn-app/src/loading/village.rs` : `badge_frame` → `badge_pose`
  (image **et** déplacement de l'aframe), `badge_point` (échelle `quest::SCALE`),
  poussée de la pastille au point décalé, tests
  `the_ready_badge_only_exists_when_production_is_over` (mise à jour) et
  `the_ready_badge_sits_above_the_habitat_pivot` (nouveau, par `compose`).
- `research/149-pastille-position.md`
- ce fichier

## Commandes lancées

```bash
llvm-objdump -d --start-address=0x60d28c --stop-address=0x60d400 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so        # 0070d28c, slot +0x80
llvm-objdump -d --start-address=0x63c1b0 --stop-address=0x63c2c0 …   # 0073c1b0
llvm-objdump -d --start-address=0x61025c --stop-address=0x6103a0 …   # 0071025c
llvm-objdump -d --start-address=0x7565dc --stop-address=0x756680 …   # 008565dc
python3 tools/cases.py --addr 0x65bfe4 --show --lines 40
python3 tools/cases.py --addr 0x78b8e8 --show --lines 40
python3 tools/cases.py --addr 0x78baac --show --lines 60
python3 tools/cases.py --addr 0x869bcc --show --lines 60
# analyse de meta/24_004.bin (script jetable hors dépôt, /tmp) :
#   anim 0x2e = 1 aframe (157) → image 185, durée 64, x 0, y -34
cargo test --locked -p reborn-app loading::village
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=35 \
  ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : le propriétaire juge l'écran.
- **Le terme `DAT_019ac320 × zoom × [objet+0x350]`** (hauteur de l'étiquette
  de nom) n'est pas reproduit ; son signe dépend de métriques de police que le
  cache local n'a pas.
- Le fondu `UI+0xacd` de `0070d28c` (alpha modulé par `UI+0xcc0`) : pastille
  opaque.
- Les états 3, 4 et 5 de `0070e2fc` (animations `0x2f`, `0x82`, `0x83`) et le
  monde dino restent hors du profil neuf.

## UNKNOWNS proposées pour l'intégrateur

- **Décalage vertical de la pastille** : `0070d28c` ajoute
  `DAT_019ac320 × UI+0x11e50 × [objet+0x350]` (signe plus, donc vers le bas),
  où `+0x350` est la hauteur de l'étiquette de nom mesurée par `0070bdd0`
  (police de la définition par `006660c8`, glyphes `00665f6c` / `00666220`,
  métriques signées `0078b8e8`, rectangle `0078baac`). Le client ne dessine pas
  cette étiquette et ne calcule pas ses métriques : le terme est laissé à zéro
  plutôt que d'inventer une hauteur. À trancher quand l'étiquette de nom des
  objets sera elle-même reproduite.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Quand le décompte de production de P6 est à zéro (« Prêt »), la bulle bleue et
sa pièce d'or apparaissent **au-dessus** du point de pose de l'habitat : le
bord haut de la bulle 64 px au-dessus du pivot, son centre 34 px au-dessus,
toujours à la profondeur de l'habitat dans la liste triée. Pendant la
production, rien. Aucun résultat n'est déclaré validé : seul le propriétaire
tranche.
