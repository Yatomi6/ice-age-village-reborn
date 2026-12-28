# ART04 — Cadres et fonds extensibles (remise)

Remise du 28 décembre 2026, base `d10edf89c928475172659ac1a133a4eec64cefe1`,
branche `agent/ui-lot-art04-art06-art08-vil07`, worktree isolé. Écriture limitée
à `crates/reborn-app/src/textures.rs` et à cette note. Travail sans Ghidra, sans
comparaison ni estimation sur capture, et tests synthétiques sans cache ni GPU.

## Décision et méthode

Audit de `nine_slice_parts`, `Sprite::nine_slice` et des appelants de plaques
(`Skin::panel`, `control`, `plate`, `bar`, `button`) : coins, jointures,
destination plus petite que les marges, couche de teinte et tailles négatives.
Provenance des valeurs : convention client C37 (`research/75` : géométrie,
textes, atlas partiels ; `docs/progress/ui-src02.md` S06/S09/S18), confiance
basse sur la marge `0,22×min`, élevée sur l’arithmétique Rust.

**Défaut établi et corrigé** — `nine_slice_parts` calculait `scale` avec
`dest.w / source.w` et bornait les marges destination par `dest.w * 0.5`.
Avec une destination de largeur ou de hauteur négative, `dest_inset_x` ou
`dest_inset_y` devenait négative : `dx[1] < dest.x` et `dx[2] > dest.x`, d’où
des tranches de largeur ou de hauteur négative. Une source de taille nulle
donnait une division par zéro (`scale` infini) et `f32::clamp` paniquait sur
une borne supérieure négative `source.w * 0.5`. Une marge `NaN` ou infinie
propageait des coordonnées non finies.

Correction : dimensions source et destination bornées à `>= 0` et rendues
finies (une valeur non finie vaut zéro), marge non finie remplacée par zéro,
`scale` valant zéro si une dimension source est nulle, bords construits à partir
des largeurs/hauteurs bornées. Le comportement pour une source et une
destination positives est strictement inchangé (mêmes rectangles que les tests
existants). Coins : toujours `inset × scale` borné à la moitié de la
destination ; jointures : les tranches voisines partagent exactement le même
bord ; aire totale = `dest.w × dest.h`. Couche de teinte : `Sprite::nine_slice`
transmet la teinte à `Sprite::tinted` pour chaque tranche non vide
(`draw_texture_ex` avec `color = tint`) ; le repli `control` l’applique canal
par canal via `tint_color` (déjà couvert par
`fallback_tint_multiplies_every_channel_not_the_red_into_alpha`).

## Constats

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Destination `(7,9,−10,5)` ou `(5,−10)` | `Skin::panel`, `control`, `plate`, `bar`, `button` → `Sprite::nine_slice` | `nine_slice_parts` | Rectangle client | Aucune taille négative, coordonnées finies | Avant : largeurs/hauteurs négatives (`dest.w*0.5` négatif). Après : toutes les tranches nulles ou positives, aire 0 | Élevée (défaut reproduit, test) |
| Destination plus petite que les marges, ex. `4×3` avec marge 20 sur source `40×30` | idem | `nine_slice_parts` | Rectangle client | Marges bornées à la moitié de la destination, coins conservés, aucune aire perdue | Marges `2` et `1,5`, tranche centrale de largeur nulle, aire = 12 = `4×3`, jointures exactes | Élevée (test `nine_slice_joins_touch_and_never_go_negative`) |
| Source nulle ou négative, marge `NaN`/infinie, destination non finie | idem | `nine_slice_parts` | En-tête `Module::Image` ou appel synthétique | Aucune panique, aucune coordonnée non finie, tailles non négatives | Avant : `clamp` panique sur borne négative, `scale` infini sur source nulle. Après : rectangle nul, valeurs finies | Élevée (test `nine_slice_rejects_empty_or_non_finite_inputs`) |
| Coins et centre d’une source `40×30`, destination `200×80`, marge 6 | `Skin::panel` (module 471 de `24_004`) | `nine_slice_parts` | Module image local | Coins fixes à l’échelle, centre étiré, bords exacts | Inchangé : coin `(10,20,6,6) → (3,5,16,16)`, centre `(16,26,28,18) → (19,21,168,48)` | Élevée (test existant `nine_slice_keeps_corners_fixed_and_fills_the_center`) |
| Tailles minimales `1×1`, `2×3`, `8×8` | idem | `nine_slice_parts` | Rectangle client | Tailles non négatives, aire conservée | Inchangé, test existant conservé | Élevée |
| Teinte d’état sur plaque et repli | `scene_ui.rs:511` (`control`), `Texture` `tinted` | `Sprite::nine_slice`, `tint_color` | État bouton (`WHITE`, `GRAY`, `LIGHTGRAY`) | Teinte transmise à chaque tranche ; repli multiplié sur les quatre canaux | `tint` passé à `tinted` pour les 9 tranches non vides ; repli couvert par le test existant | Élevée (lecture + test existant) |

Point laissé ouvert : la marge `0,22×min(source.w, source.h)` reste une
convention client sans source décodée ; le bord d’un atlas linéaire reste
traité par `sample_rect` (ART02). Aucun branchement `main.rs` n’est nécessaire.

## Fichiers modifiés

- `crates/reborn-app/src/textures.rs` : `nine_slice_parts` (dimensions bornées
  et finies) ; nouveaux tests `nine_slice_joins_touch_and_never_go_negative` et
  `nine_slice_rejects_empty_or_non_finite_inputs`.
- `docs/progress/ui-art04.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD` → base
  `d10edf89c928475172659ac1a133a4eec64cefe1`, arbre propre.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app textures::tests`
  → 16 passed, 0 failed.

## Limites

- Pas de Ghidra ni de capture : la conformité d’origine de la marge nine-slice
  et l’identité visuelle des plaques restent non tranchées.
- Les tests valident la géométrie et les coordonnées en logiciel ; aucun rendu
  GPU n’a été capturé ni comparé.
- Le cache local n’a pas été lu ; aucune donnée propriétaire n’entre dans Git.

## Prochain contrôle

HUD04 (plaque et emblème VIP) et les écrans qui utilisent `Skin::panel` /
`control` réutilisent `nine_slice_parts` ; l’intégrateur relance
`cargo test --locked -p reborn-app`, `./dev build` et `./dev smoke`.

## Vérification finale du lot (après les quatre fiches)

- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  **304 passed, 0 failed, 1 ignored**.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets`
  → aucune erreur ; seul l’avertissement préexistant `plate` (`textures.rs:413`)
  subsiste.
- `./dev build` → OK (avertissements préexistants).
- `./dev smoke` → 120 images, mode 0, sortie nulle.
- `./dev agent check` → OK (build, tests workspace, Clippy, 143 tests Python).
- `python3 tools/infra/links.py` et `./dev guard` → OK.
