# 166 — pastille « production prête » : la mesure multi-habitats, et `h` n'est pas le levier

Lot `pastille-position-6`. Retour du propriétaire (essai du 30 décembre, après
`aa0e38d`) : « **ce n'est pas assez haut encore, il faut continuer les
recherches** », après quatre tours qui n'ont bougé que `h`
(`−22` → `−44` → `−88`).

Sources : les captures de l'original **hors dépôt**
(`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`), le dump des
20 233 fonctions, le désassemblage brut de
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (base Ghidra = ELF + `0x100000`).

## 1. Ce que la mesure établit (angle A, refait par masques de couleur)

Relevé neuf sur `screenshot-2026-12-26_22-03-58-1-default.png` (1168 × 730,
canevas 960 × 600, la bulle, module 221 de 60 px, y mesure 57 px de canevas).
Masque de l'anneau bleu : `b > 235 ∧ 170 < g < 215 ∧ 30 < r < 100` ; le centre
retenu est le centroïde de la pièce d'or (`r > 150 ∧ b < 120 ∧ g > 90`), qui
est le point de pose de la pastille (`0070d28c`, module 79 à `(−18, −19)` de
taille 39 × 38, donc centre = point à 1 px près).

Huit pastilles (canevas) :

| # | x | y (pièce) | # | x | y (pièce) |
|---|---|---|---|---|---|
| 1 | 623,8 | 135,4 | 5 | 623,8 | 209,2 |
| 2 | 443,8 | 159,9 | 6 | 533,4 | 264,8 |
| 3 | 533,4 | 163,5 | 7 | 510,8 | 398,9 |
| 4 | 353,8 | 171,2 | 8 | 398,2 | 419,4 |

Le second relevé (`22-04-38`, sept pastilles) redonne les **mêmes abscisses au
dixième** : la mesure est stable.

### 1.1 Le réseau des abscisses donne le zoom de l'original

`0065bfe4` / `0065c014` projettent `project(x + h, y + w)` =
`[(u − v) × 24, (u + v) × 12]` (`GRID = half [24, 12]`), puis `00869bcc`
applique le zoom. L'abscisse écran est donc un réseau de pas `24 × zoom`.

Abscisses mesurées : 353,8 / 398,2 / 443,8 / 533,4 ×2 / 623,8 ×2. Écarts :
44,4 / 90,0 / 179,6 / 270,0 = **1 / 2 / 4 / 6 pas de 45,0 px**, résidu ≤ 0,6 px.

```text
24 × zoom = 45,0  ->  zoom du village de l'original = 1,884 ± 0,012
```

soit **2,292 px par maille** sur la capture 1168 × 730 (une maille = 24 px de
canevas).

### 1.2 Le réseau des ordonnées donne `|h|`

Le point de pose est un multiple de 12 mailles, donc `12 × zoom = 22,6 px`.
`0070d28c` pose la pastille à `y_pose + 34 + h × zoom`. En prenant la pastille
4 comme origine, les écarts d'ordonnée donnent, avec la contrainte de parité
`(u − v) ≡ (u + v) (mod 2)` (une empreinte donne `u = x + h`, `v = y + w`) :

| # | Δx / 45 | Δy / 22,6 | multiple retenu | résidu (px) |
|---|---|---|---|---|
| 1 | 6 | −1,59 | −2 | +9,4 |
| 2 | 2 | −0,50 | 0 | −11,3 |
| 3 | 4 | −0,34 | 0 | −7,7 |
| 5 | 6 | +1,69 | +2 | −7,1 |
| 6 | 4 | +4,16 | +4 | +3,3 |
| 7 | 3,5 | +10,12 | +10 | +2,0 |
| 8 | 1 | +11,03 | +11 | −0,1 |

Le décalage absolu `34 + |h| × zoom` se mesure alors sur la même grille :

```text
y_pose = 12 × k, badge = y_pose − 34 − |h| × 1,884
-> |h| = 81,6 ou 93,6 selon le multiple (k) retenu   =>   |h| = 88 ± 6
```

**Conclusion sur `h`** : la constante courante (`−88`) est déjà **au milieu de
la seule plage mesurable**. Monter encore n'est pas sourcé ; la borne haute
mesurable est **−94**.

### 1.3 Ce que la mesure invalide

- **l'ancre « sommet de l'habitat »** : la distance pastille → premier pixel
  coloré sous la pastille (bande de 7 px, saturation > 70, hors vert des
  sapins) vaut **48,9 / 35,8 / 32,1 / 41,5 / 48,5 / 29,6 / 44,8** px de canevas
  sur les sept pastilles lisibles. De 29,6 à 48,9 : **aucune constante**. La
  ligne « sommet » est écartée.
- **l'ancre « centre de la parcelle »** : elle déplacerait chaque pastille de
  `12 × (w + h) / 2` mailles (48 px pour une empreinte 4 × 4), donc jusqu'à 90
  px de canevas d'un habitat à l'autre — incompatible avec le réseau mesuré,
  qui ne laisse que **±6 mailles** de dispersion.
- **le pied de l'empreinte reste donc la seule ancre compatible**, ce que dit
  aussi le binaire : `0073c1b0` projette `+0x240/+0x244`, c'est-à-dire le point
  de pose `0073c23c` que partage le corps de l'habitat.

## 2. L'angle B : le monde du client est 9,5 % plus grand que celui de l'original

C'est le seul mécanisme que la mesure laisse debout, et il a le bon signe.

| | original | client |
|---|---|---|
| zoom | 1,884 | 2,2 (`village.rs` l. 80) |
| hauteur de référence du canevas | 600 | `REFERENCE_HEIGHT` = 640 (`loading.rs` l. 12) |
| px par maille et par px de canevas | `1,884 / 600 = 3,14·10⁻³` | `2,2 / 640 = 3,44·10⁻³` |

**+9,5 %.** Or l'habitat est peint à `zoom × 0,5 × facteur` (`004c78b8`,
`00856608`), tandis que **la pastille est peinte à l'échelle fixe 1,0**
(`008565e4(0x3f800000)` dans `0070d28c`) et son aframe vaut **34 px fixes**
(`00856964` → `0078bdb4` reçoit l'échelle `1,0` du sprite). Un monde 9,5 % plus
grand fait donc grossir l'habitat sans écarter la pastille de son point de
pose figé : la pastille se lit « encore trop bas » alors que sa cote en mailles
est juste.

Vérification de la cohérence des unités : la bulle de 60 px mesure **57 px de
canevas** sur la capture, ce qui fixe le canevas à 960 × 600 et confirme que la
pastille n'est **pas** mise à l'échelle du monde.

Correction chiffrée possible dans le seul fichier autorisé : ramener la mesure
au repère du client,

```text
34 / zoom + |h| = 106 ± 6 mailles     avec zoom = 2,2
-> |h| = 90,5   (au lieu de 88)
```

soit **2,5 px** de plus à l'échelle 1, **1,9 px** en boutique. Le reste de
l'écart n'est pas atteignable par `h` : il faudrait changer le zoom ou
`REFERENCE_HEIGHT`, hors périmètre de ce lot.

## 3. Les angles C, D et E, clos par ce lot

- **C — la pile non initialisée (`rect.y`)** : `0070bdd0` n'écrit `sp + 0x64`
  nulle part. Désassemblage complet de la fonction (ELF `60bdd0`–`60c490`) :
  `add x3, sp, #0x60` à `60c0dc` (l'argument de `0078baac`) et
  `ldr w8, [sp, #0x64]` à `60c39c` sont les **seuls** accès à ce créneau. Le
  troisième candidat reste non mesurable, et aucune table de métriques ne
  descend plus bas : `y(k = 1)` des huit polices latines vaut −22 / −25 / −28 /
  −40 / −11 / −21 / −23 / −8.
- **D — placement des modules** : `Painter::frame` applique bien le décalage
  `delta[i] × item.scale[i]` (`reborn-render/src/lib.rs`), soit `(−29, −30)`
  pour la bulle (221) et `(−18, −19)` pour la pièce (79), à l'échelle 1,0 de la
  pastille. Rien n'est oublié.
- **E — second étage** : le désassemblage brut de `0070d28c`
  (ELF `60d28c`–`60d3e4`) ne contient **qu'un seul `fadd`** (`60d350`,
  `fadd s1, s9, s0`) ; le terme est `[objet+0x350] × [monde+0x38] ×
  UI+0x11e50`, point. Le second `fadd` cherché n'existe pas. Le fondu
  `UI+0xacd` (`60d3bc`) n'est lu qu'après, pour le canal alpha.

## 4. Fichiers touchés

- `crates/reborn-app/src/loading/village.rs` :
  - `BADGE_LABEL_HEIGHT` : `-88.` → **`-90.5`**, documenté par la mesure
    (§1), la comparaison d'échelle (§2) et les angles C/D/E ;
  - test neuf `the_label_height_follows_the_measured_badge_lattice` : le réseau
    des abscisses (pas de 45,0 px, `zoom = 1,884 ± 0,012`), la cote de 106 ± 6
    mailles, et la dispersion des distances à la ligne « sommet » (29,6 à
    48,9 px) ;
  - `the_label_height_is_the_last_line_plus_the_second_metric` et
    `the_ready_badge_rises_by_the_label_height_at_the_world_scale` mis à jour
    (`[320, 355,5]`, 63,35 px en boutique, 199,1 px à zoom 2,2).
- `research/166-pastille-position-6.md`, ce fichier ;
  `docs/progress/relais-pastille-position-6.md`.

**Non modifié** : l'aframe `(0, −34)`, l'ancrage des modules, le point de pose
(`0073c23c`), `quest::SCALE`, `walkers.rs`, `hud.rs`, le zoom et
`REFERENCE_HEIGHT`.

## 5. Commandes

```bash
python3 tools/cases.py --addr 0x73c1b0 --show     # +0x240/+0x244 projetés
/usr/bin/llvm-objdump -d --start-address=0x60d28c --stop-address=0x60d3f0 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so      # un seul fadd (60d350)
/usr/bin/llvm-objdump -d --start-address=0x60bdd0 --stop-address=0x60c490 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so | grep 'sp, #0x6'
# relevé des pastilles par masques de couleur sur les captures (hors dépôt)
cargo test --locked -p reborn-app loading::village
```

## 6. Ce qui reste ouvert

- Le **zoom du monde** (`2,2` en hauteur de référence 640) contre celui de
  l'original (`1,884` en hauteur 600) : 9,5 % d'écart. C'est la cause
  probable du « encore trop bas » ; le corriger touche `loading.rs`
  (`REFERENCE_HEIGHT`) ou le zoom d'intro, hors de ce lot.
- `h` **varie par habitat** de quelques mailles (résidus tous du même signe,
  jusqu'à 6 mailles) : `0070bdd0` lit la police de l'étiquette **du modèle**
  (`def+0xb8`, `def+0x12c`), dont `y(k = 1)` va de −8 à −40 selon la famille.
  Une constante unique ne peut pas être exacte pour les huit.
- `rect.y` reste une pile non initialisée, non mesurable.
