# VIL07 — Terrain et raccords de tuiles (remise)

Remise du 28 décembre 2026, base `d10edf89c928475172659ac1a133a4eec64cefe1`,
branche `agent/ui-lot-art04-art06-art08-vil07`, worktree isolé. Écriture limitée
à `crates/reborn-app/src/textures.rs` et à cette note. Travail sans Ghidra, sans
comparaison ni estimation sur capture, et tests synthétiques sans cache ni GPU.

## Décision et méthode

Audit de `Skin::ground` et de la boucle de répétition (`17_000` module 12,
rayonnement neige) avec `research/26` (grille et projection), `research/32`
(rendu), `research/05` (`17_000` : 1020×1212, 18 modules, rôle non décodé),
`docs/progress/ui-src02.md` S11 et `docs/progress/textures-originales.md`
(R7 : neige `17_000` module 12, répétition et échelle approximatives ;
confiance moyenne sur le rôle du module, basse sur l’échelle). Aucune source
de cache n’est lue par les tests.

**Bilan géométrique** — Pour une échelle fractionnaire, la boucle existante
arrondit chaque bord au pixel (`tx.round()`, `(tx + w).round()`). La tuile
suivante commence à `tx + w`, donc son bord gauche arrondi est exactement le
bord droit arrondi de la précédente ; les tuiles contiguës ne laissent ni trou
ni chevauchement, sur toute la largeur et toute la hauteur de l’écran, pour
l’origine projetée et les quatre résolutions utiles. Ce comportement est
conservé et désormais couvert par un test.

**Défaut établi et corrigé** — `Skin::ground` retournait `true` même avec une
échelle `0`, négative, `NaN` ou infinie (ou une origine non finie) : la boucle
ne produisait alors aucun rectangle. Or `main.rs` n’active le repli à deux
triangles de neige que si `skin.ground(...)` rend `false` : un sol vide pouvait
donc être déclaré dessiné (« trou » non justifié). `ground` passe maintenant par
`ground_rects`, qui refuse ces entrées (ainsi qu’une dimension de module ou
d’écran non finie ou nulle) et retourne une liste vide ; `ground` rend alors
`false` et le repli du client s’applique. Bornes de largeur `128..2048` et de
hauteur minimale 32 conservées (convention client R7, confiance basse).

Bordure et transparence : le module est validé par `module()`/`source()` et
échantillonné avec la marge demi-texel `sample_rect` (ART02), inchangés. Les
propriétés de transparence interne du module `17_000` restent inconnues sans
source décodée.

## Constats

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Tuiles contiguës, zooms `0,137` à `7,3`, origines fractionnaires et négatives, écrans 938×522, 1168×730, 1280×720, 1024×768 | `main.rs:5433` → `Skin::ground` | `ground_rects` | Module `17_000` 1020×1212 (`research/05`), origine projetée | Bords arrondis au pixel partagés exactement, aucune tuile négative, couverture complète de l’écran | Jointures horizontales et verticales égales (`x + w == x'`, `y + h == y'`), premier bord ≤ 0, dernier bord ≥ écran, largeurs/hauteurs entières ≥ 1 | Élevée (test `ground_tiles_touch_without_gap_or_overlap_at_fractional_zoom`) |
| Échelle `0`, `-1`, `NaN`, `+inf` ; origine `NaN`/infinie ; module de largeur nulle ; écran de largeur nulle | idem | `ground_rects`, `Skin::ground` | Échelle caméra et dimensions d’écran | Aucun rectangle, retour faux pour laisser le repli du client | `ground_rects` vide ; `Skin::ground` faux (module absent testé sans GPU) | Élevée (défaut reproduit : avant, `ground` rendait vrai sans aucun rectangle) ; test `ground_rejects_invalid_zoom_without_false_success` |
| Module `17_000` absent du cache | `main.rs:5433` | `Skin::ground` | Cache local absent | Retour faux, deux triangles `(226,237,247)` dessinés par `main.rs` | Retour faux, inchangé | Élevée (test existant `partial_cache_needs_no_gpu_for_missing_sprites` + nouveau test) |
| Bordure d’atlas et transparence du module de sol | `Sprite::tinted` | `sample_rect`, `module`, `source` | En-tête BSPRITE et format `0x4444` (`research/05`) | Marge demi-texel et validation des bornes conservées | Inchangé (ART02) | Élevée sur le code ; moyenne sur la conformité |

Point laissé ouvert : le rôle exact du module 12 de `17_000` et l’échelle de
répétition restent des conventions client (`research/05`,
`docs/progress/ui-src02.md` S11). Aucun branchement `main.rs` n’est nécessaire :
le retour booléen de `skin.ground` est déjà consommé comme condition du repli.

## Fichiers modifiés

- `crates/reborn-app/src/textures.rs` : `ground_rects`, `Skin::ground` ;
  nouveaux tests `assert_ground_seams`,
  `ground_tiles_touch_without_gap_or_overlap_at_fractional_zoom` et
  `ground_rejects_invalid_zoom_without_false_success`.
- `docs/progress/ui-vil07.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD` → base
  `d10edf89c928475172659ac1a133a4eec64cefe1`.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app textures::tests`
  → 21 passed, 0 failed.

## Limites

- Pas de Ghidra ni de capture : identité visuelle du sol, rôle du module 12 et
  échelle restent non tranchés.
- Les tests valident la géométrie en logiciel ; aucun rendu GPU du pavage n’a
  été capturé.
- Le cache local n’a pas été lu ; aucune donnée propriétaire n’entre dans Git.

## Prochain contrôle

Intégrateur : relancer `cargo test --locked -p reborn-app`, `./dev build` et
`./dev smoke` ; ANI07 (décor et bâtiments) et VAL01 réutilisent le sol du
village.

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
