# Relais `pastille-position-2` — la pastille reste mal placée

Consigne : [`docs/prompts/relais-pastille-position-2.md`](../prompts/relais-pastille-position-2.md).
Note de recherche : [`research/150-pastille-position-2.md`](../../research/150-pastille-position-2.md).
Lot précédent : [`relais-pastille-position.md`](relais-pastille-position.md)
(l'aframe `−34 px`, fusionné).
Aucune vérification visuelle (consigne) : le propriétaire juge l'écran.

Retour du propriétaire (essai du 30 décembre) : « la pastille n'est toujours pas
au bon endroit ».

## Position ATTENDUE / position OBTENUE

| | point de pose | bulle 60 × 61 | pièce 39 × 38 |
|---|---|---|---|
| **obtenu** (client) | `(x_proj, y_proj − 34)` | origine `(x_proj − 29, y_proj − 64)` | origine `(x_proj − 18, y_proj − 53)` |
| **attendu** (`0070d28c`) | `(x_proj, y_proj − 34 + h·DAT×zoom)` | idem `+ h·DAT×zoom` | idem `+ h·DAT×zoom` |

- **Écart** : `h × DAT_019ac320 × (UI+0x11e50)` pixels, **vertical seulement**
  (`fadd s1, s9, s0`, `mov v0.16b, v8.16b` : `x` n'est jamais touché).
- Au point de test du client (`pivot = [320, 480]`, échelle 1) : **obtenu
  `[320, 446]`**, **attendu `[320, 446 + h]`**.
- **Direction** : `h < 0` (bord haut de l'étiquette, au-dessus du pivot)
  → le client est **trop BAS** de `|h|·DAT×zoom` px, la pastille doit **monter**.
  `h > 0` → trop haut, elle doit descendre. Le signe n'est pas prouvé : c'est
  une hypothèse tirée de la table `x` du même format
  (`0070b34c`, miroir `-1 - m` → `m = −largeur/2 < 0`).
- **Le facteur** `DAT_019ac320 × UI+0x11e50` est l'échelle du monde à l'écran
  (`00869bcc` : `(pos − origine) × [monde+0x38] + ancre`, `DAT_019ac320 =
  [monde+0x38]`) : `× 0,7` en boutique, `× 1` ailleurs, **× le zoom caméra**.
  L'écart grandit donc avec le zoom : la pastille suit le même facteur que
  l'étiquette de nom (`0070c830` pose l'étiquette à `DAT×zoom`) et que le corps
  pour la projection ; le corps, lui, ne subit **aucun** terme
  (`0071025c` : `bl 0073c1b0` puis `0085662c`, rien d'autre).

## Réponses aux quatre points de la consigne

1. **`[objet+0x350]`** : **non nulle** sur le profil neuf. `0070bdd0` est le
   slot `+0x18` de la vtable `01933b30` (`.rela.dyn`), et son garde
   `+0x128 != 0` est satisfait dès la construction : `00709928` appelle
   `0070fa8c`, qui crée le sprite de la pastille (ressource `/24`). La valeur est
   la hauteur mesurée de l'étiquette de nom de la définition (`min` de
   `rect.y`, `m0 + m_dernière`, `m1 + m_dernière` via `0078b8e8`, table
   `font+0xd0` signée × `font+0x254`). **Valeur non calculable** : la ressource
   de police n'est pas dans le cache (`fonts/` n'a que `glyph-map.json`).
   Seule une valeur nulle est exclue tant que la police a ses métriques.
2. **Attendu / obtenu** : ci-dessus (chiffré et orienté).
3. **`0070d28c` en assembleur** : ELF `60d314`–`60d358` recopié dans
   `research/150` §1 : `bl 0073c1b0` → `fmul (DAT × zoom)` → `fmul (× 0x350)`
   → `fadd s1, s9, s0` → `mov v0, v8` → `bl 008565dc`. La projection est la même
   que celle du corps (`0071025c`, ELF `610298`, appel identique à `0073c1b0`).
4. **Même facteur que le corps** : pour la *position*, oui — corps et pastille
   partagent le point de `0073c1b0`. Pour l'*échelle*, non : la pastille est
   posée à 1,0 (`fmov s0, #1.0`) comme le corps à 1,0 pour sa feuille, mais son
   terme vertical est multiplié par `DAT × zoom`. L'écart **grandit avec le
   zoom** et vaut 0,7 fois moins en boutique.

## Fichiers modifiés

- `crates/reborn-app/src/loading/village.rs` : `badge_point(pivot, offset,
  label_height)` (terme vertical documenté, `draw` passe `0.` — pas de valeur
  inventée), test `the_ready_badge_point_moves_vertically_with_the_label_height`.
  Comportement à l'écran **inchangé** depuis le lot 149 (`−34 px`).
- `research/150-pastille-position-2.md`
- ce fichier

## Commandes lancées

```bash
/usr/bin/llvm-objdump -d --start-address=0x60d28c --stop-address=0x60d400 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so            # 0070d28c, slot +0x80
/usr/bin/llvm-objdump -d --start-address=0x61025c --stop-address=0x6103c0 …   # corps
/usr/bin/llvm-objdump -d --start-address=0x63c1b0 --stop-address=0x63c2d0 …   # 0073c1b0
#   (ELF 769bcc = 00869bcc, 756964 = 00856964) dans le désassemblage complet
readelf -r ~/apks/iav_work/lib/arm64-v8a/libiceage.so | grep 0x1833b30…       # vtable 01933b30
python3 tools/cases.py --addr 0x70bdd0 --show --lines 263
python3 tools/cases.py --addr 0x709fec --show --lines 200
python3 tools/cases.py --addr 0x70b34c --show --lines 120
python3 tools/cases.py --addr 0x70c830 --show --lines 200
python3 tools/cases.py --addr 0x78b8e8 --show --lines 40
cargo test --locked -p reborn-app loading::village
./dev check
```

## Ce qui reste non vérifié

- Aucune comparaison visuelle : le propriétaire juge l'écran.
- La valeur de `[objet+0x350]` (métriques de la police de l'étiquette).
- Le signe de cette hauteur (hypothèse argumentée, pas preuve).
- L'étiquette de nom n'est pas dessinée par le client : même avec la hauteur,
  la pastille serait seule au-dessus du pivot.
- Le fondu `UI+0xacd` de `0070d28c`.

## UNKNOWNS proposées pour l'intégrateur

- **Hauteur de l'étiquette de nom (`[objet+0x350]`)** : `0070d28c` ajoute à la
  pastille `DAT_019ac320 × UI+0x11e50 × [objet+0x350]`, où `+0x350` est la
  hauteur de l'étiquette mesurée par `0070bdd0` (police de la définition par
  `006660c8` / `00665f6c` / `006e1f58`, glyphe `0078b9a0`, métriques signées
  `0078b8e8` sur `font+0xd0`, rectangle `0078baac`). Les tables de métriques
  (`0x98 / 0xb0 / 0xc8 / 0xd0 / 0x1f0 / 0x200 / 0x210 / 0x254`) vivent dans la
  ressource de police, absente du cache local. Le client laisse le terme à zéro
  plutôt que d'inventer une hauteur. À reprendre avec l'étiquette de nom des
  objets ; l'écart actuel est de `h · DAT × zoom` pixels, vertical.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Quand le décompte de production est à zéro (« Prêt »), la bulle bleue et sa
pièce apparaissent, comme depuis le lot 149, **34 px au-dessus** du point de
pose de l'habitat (bulle : bord haut 64 px au-dessus du pivot, centre 34 px
au-dessus). Si elles vous paraissent **trop basses**, l'écart est
`|h|·DAT×zoom` px (le terme manquant) ; si elles vous paraissent **trop
hautes**, c'est le signe inverse. Aucun résultat n'est déclaré validé : seul le
propriétaire tranche.
