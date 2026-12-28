# ART02 — Transparence et bords d’atlas (remise)

Remise du 28 décembre 2026, base `ca009876a6d8958d786e510cbf0c212f5fac08af`,
branche `agent/ui-lot-art02-art05`, worktree isolé. Écriture limitée à
`crates/reborn-app/src/textures.rs` et à cette note. Travail sans Ghidra, sans
comparaison ni estimation sur capture, et tests sur données synthétiques sans
cache ni GPU.

## Décision et méthode

Audit de `prepare` (clé magenta, alpha), `filter_mode` (filtrage par atlas),
`sample_rect` (marge demi-texel) et de l’alpha sur deux régions adjacentes.
Un seul défaut établi dans le périmètre : la marge de `sample_rect` était
conditionnée à `w > 1` / `h > 1`. Un module d’un seul texel gardait donc ses
bords sur la frontière entre modules ; le filtrage linéaire y mélangeait le
texel voisin (opaque ou transparent). Correction : le rectangle se déplace
toujours d’un demi-texel et sa largeur (ou hauteur) décroît d’un texel, bornée
à zéro. Pour un module d’un texel, le rectangle devient une ligne de largeur
nulle placée sur le centre du texel ; `draw_texture_ex` (`macroquad 0.4.16`)
dessine alors le quad avec des coordonnées de texture égales et échantillonne
un seul texel, sans débordement. Le comportement des modules plus grands que
un texel est inchangé (mêmes coordonnées qu’auparavant).

## Constats

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Modules adjacents `(0,0,4,4)` opaque et `(4,0,4,4)` transparent d’un atlas synthétique 8×1 | `Skin::*` → `Sprite::tinted`, `hud_frame`, `nine_slice` | `sample_rect` | Rectangles `Module::Image` décodés (`research/05`) | Bords échantillonnés strictement dans le module ; aucun mélange du voisin | `x=0,5`/`right=3,5` pour A, `x=4,5`/`right=7,5` pour B ; bords de A rouge opaque (alpha 1), bord de B alpha 0. Le bord non décalé `4,0` aurait pesé texels 3 et 4 (`[0,5; 0,5]`) | Élevée (calcul exact + test) |
| Module de largeur 1 (ou hauteur 1) dans un atlas | idem | `sample_rect` | Module synthétique | Un seul texel échantillonné, sans les deux voisins | Avant : rectangle `(4,0,1,4)` intact, bords sur la frontière → mélange des voisins au filtrage linéaire. Après : `(4,5,0,5,0,3)`, coordonnée constante `8` → texel 4 seul | Élevée (défaut reproduit) |
| Texte `keyed_coverage_is_applied_once_only_to_4444` : pixels magenta, blanc, autre ; `prepare` sans format, `0x8888`, puis `0x4444` deux fois | `load_atlases` (`main.rs:135`) | `prepare` | Format BSPRITE `pixel_format` (`research/05`) | Clé appliquée une seule fois, uniquement à `0x4444` ; alpha = couverture verte | Comportement conforme, test existant conservé sans changement | Élevée |
| Noms `1_000`, `1.pak_000`, `24.pak_004`, `50.pak_000` | `load_atlases` (`main.rs:137`, `402`) | `filter_mode` | Nom de fichier local | Nearest pour les polices bitmap `1_*`, linéaire sinon | Conforme (tests existants conservés) | Élevée |
| Même rectangle source passé à `tinted` et à `nine_slice` | `nine_slice_parts` → `Sprite::tinted` | `nine_slice` / `sample_rect` | Rectangles de découpe | Aucune double conversion : marge appliquée une fois, à la source brute | Conforme : `nine_slice_parts` reçoit le rectangle brut, seul `tinted` applique la marge | Élevée (lecture) |

Points hors périmètre laissés ouverts : `flush_draws` (`main.rs`, lecture
seule) trace les commandes de `reborn-render` avec le rectangle source brut,
sans marge demi-texel ; un atlas linéaire animé ou composé peut donc encore
mélanger ses bords. Destinataire : ART03 / intégrateur. La marge s’applique
aussi aux atlas `Nearest` (polices), mais aucun `Sprite` de `textures.rs`
n’est construit sur `1_000` dans le client actuel (polices via
`reborn-render`) ; point signalé, sans changement.

## Fichiers modifiés

- `crates/reborn-app/src/textures.rs` : `sample_rect` (décalage demi-texel
  inconditionnel et réduction bornée à zéro) ; test existant
  `sprite_sampling_stays_within_texel_centers` mis à jour ; nouveaux tests
  `adjacent_modules_never_share_a_texel` et
  `one_texel_module_samples_a_single_texel` (calcul de poids linéaires
  synthétique, sans GPU).
- `docs/progress/ui-art02.md` : cette note.

## Commandes réellement exécutées

- `git status -sb` → branche `agent/ui-lot-art02-art05` propre au départ.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app textures::tests` →
  14 passed, 0 failed.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` → **267 passed,
  0 failed, 1 ignored**.
- `rustfmt --edition 2021` sur les deux fichiers modifiés → aucune différence.
- `./dev build` → OK (avertissements `dead_code` préexistants).
- `./dev smoke` (sans `xvfb-run`, absent de la machine ; affichage disponible) →
  120 images, mode 0, 182,4 FPS, sortie nulle.

## Limites

- Pas de Ghidra ni de capture : la conformité d’origine de la marge
  demi-texel reste une convention client (confiance moyenne).
- Les tests valident le calcul des coordonnées et des poids linéaires en
  logiciel ; aucun rendu GPU n’a été capturé ni comparé à l’original.
- Les atlas réels du cache n’ont pas été lus ; aucune donnée propriétaire
  n’entre dans Git.

## Prochain contrôle

`ART03` (pivots, rotations, symétries) et `ART04` (cadres extensibles)
réutilisent `sample_rect` ; l’intégrateur devra décider si `flush_draws`
(`main.rs`) doit recevoir la même marge pour les commandes `reborn-render`.
