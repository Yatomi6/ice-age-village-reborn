# ART06 — Longueur des paragraphes et interlignes (remise)

Remise du 28 décembre 2026, base `d10edf89c928475172659ac1a133a4eec64cefe1`,
branche `agent/ui-lot-art04-art06-art08-vil07`, worktree isolé. Écriture limitée
à `crates/reborn-app/src/ui_text.rs` et à cette note. Travail sans Ghidra, sans
comparaison ni estimation sur capture, et tests synthétiques sans cache.

## Décision et méthode

Audit de `ui_text.rs` : `paragraph` libre, `Ui::paragraph`, mesure
`font.line_width` (`reborn-render/src/text.rs`, ART05), repli largeur et
interligne. Provenance des métriques : `research/25` (avances par frame et
avance de secours, confiance élevée), `main.rs` (commentaire « the glyph cell
is 51 px and `1_000` has no recovered native line spacing », `line_height`
provisoire 24 px), `ui_reborn::MIN_LABEL_SCALE = 0,55` (convention client C37,
confiance basse). Aucune interligne native n’est mesurée dans les sources
disponibles.

**Hypothèses remplacées et replis documentés**

| Hypothèse avant | Origine | Repli retenu après | Confiance |
|---|---|---|---|
| `38.` littéral répété dans le calcul d’échelle et le dessin | C37, sans source | `ParagraphMetrics::default().line_pitch = FALLBACK_LINE_PITCH` (38 px), constant nommé, surchargeable par `ParagraphMetrics` ; documenté comme repli faute d’interligne native récupérée | basse sur la valeur, élevée sur le code |
| `0.75` littéral pour la ligne de base | C37, sans source | `ParagraphMetrics::baseline = FALLBACK_BASELINE` (0,75), borné à `[0,1]` | basse |
| `widest = measure(...).fold(1., max)` (largeur plancher arbitraire 1) | C37 | largeur réelle maximale, zéro si aucune ligne ; division protégée (`preferred` quand largeur nulle) | élevée |
| Aucune borne sur échelle, largeur ou hauteur de la boîte | C37 | dimensions non finies ou négatives remplacées par zéro ; échelle toujours finie et ≥ 0 ; texte vide ou boîte vide → aucune ligne, aucune échelle négative | élevée |
| Réduction sans plancher jusqu’à illisibilité (mot sans espace, texte long) | C37 | `layout_paragraph` garde `min(preferred, MIN_LABEL_SCALE)` ; mots sans espace coupés entre caractères ; si le contenu dépasse encore la hauteur, `max_scroll` donne l’amplitude et `scroll` est borné ; nouvelles lignes visibles uniquement si leur boîte tient dans le cadre | basse sur le seuil 0,55, élevée sur la géométrie |
| `paragraph` libre : `bounds.h / (38. * max(1, n))` | C37 | signature et comportement de repli conservés (le test existant `ui_tutorial::tests::tutorial_keeps_text_and_actions_in_panel` l’exige), mais bornes assainies et constantes nommées | élevée |

`Ui::paragraph` conserve sa signature et appelle `Ui::paragraph_scrolled` avec
un défilement nul ; `Ui::paragraph_scrolled(..., scroll)` expose le défilement
explicite pour les appelants futurs. Seules les lignes entièrement dans le
cadre sont dessinées (`ParagraphLayout::visible_lines`), ce qui garantit que la
dernière ligne visible est dans la boîte.

## Constats

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Titre long `Le village enneigé des mammouths`, boîte 80 %×14 % à 938×522, 1168×730, 1280×720, 1024×768 | `Ui::paragraph` (panneaux, tutoriel), `layout_paragraph` | `layout_paragraph` | Texte synthétique, mesure 10 unités/scalaire | Échelle ≥ 0,55, toutes lignes dans la largeur, dernière ligne de base et bas de boîte ≤ hauteur | Échelle 1,0, 1 ligne, ligne de base et boîte contenues aux quatre tailles | élevée (test) |
| Plusieurs paragraphes (`\n\n`, `\n`), boîte 80 %×50 %, préférence 0,8 | idem | `layout_paragraph`, `wrap_paragraph` | Texte synthétique | Lignes vides conservées, pas de défilement quand ça tient, dernière ligne dans le cadre | Conforme aux quatre tailles, `max_scroll = 0` | élevée (test) |
| Mot sans espace de 516 caractères (`Donaudampf…` ×12), boîte 50 %×6 % | idem | `layout_paragraph`, `split_word` | Texte synthétique | Échelle lisible ≥ 0,55, découpe entre caractères dans la largeur, défilement explicite si hauteur insuffisante | Échelle 0,55, lignes ≤ largeur, `max_scroll > 0`, défilement à `max_scroll` place la dernière ligne dans le cadre | élevée (test) |
| 12 lignes, boîte 120×90, défilements `9999` et `−50` | `Ui::paragraph_scrolled` | `layout_paragraph`, `visible_lines` | Texte synthétique | Défilement borné `[0, max_scroll]` ; première/dernière ligne visibles dans le cadre | Défilement borné, lignes visibles dans `[0, h]`, défilement négatif ramené à 0 | élevée (test) |
| Texte vide, boîte nulle/négative/NaN, préférence négative/NaN | `Ui::paragraph`, `paragraph` | `layout_paragraph`, `paragraph` | Entrées synthétiques | Aucune ligne, échelle finie ≥ 0, aucune taille négative | Conforme (test `empty_text_and_invalid_bounds_draw_nothing`) | élevée (test) |
| Texte long, plusieurs paragraphes, mot sans espace, texte vide (ancienne API) | `ui_tutorial.rs:175,320` | `paragraph` | Texte synthétique | Dernière ligne dans le cadre (repli historique), aucune échelle négative | Largeur × échelle ≤ boîte, `n × 38 × échelle ≤ hauteur`, test tutoriel existant toujours vert | élevée (tests) |

Point ouvert : le seuil lisible `0,55` est une convention client
(`ui_reborn::MIN_LABEL_SCALE`), pas une mesure décodée. L’interligne 38 px
reste un repli ; une mesure native de la police `1_000` pourrait alimenter
`ParagraphMetrics`. Les appelants de `Ui::paragraph` qui peuvent déborder
(`scene_ui.rs:693`, `ui_quests.rs:984,1170`, `ui_shop.rs:1631,1898`,
`ui_nursery.rs:1043,1047`, `ui_tutorial.rs`) ne passent pas encore de
défilement : avec un texte très long, `Ui::paragraph` borne l’échelle à 0,55 et
ne dessine que les lignes entièrement dans la boîte. Branchement attendu côté
intégrateur (hors périmètre) : fournir un décalage de défilement issu de
l’entrée et appeler `Ui::paragraph_scrolled` (même arguments plus `scroll:
f32`, en pixels logiques) à la place de `Ui::paragraph`. Test attendu :
`ui_text::tests::scrolled_paragraph_clamps_scroll_and_keeps_last_line_inside`
et un appel de panneau avec défilement qui rend la dernière ligne visible.
Aucun site `main.rs` à modifier.

## Fichiers modifiés

- `crates/reborn-app/src/ui_text.rs` : `ParagraphMetrics`, `ParagraphLayout`,
  `wrap_paragraph` (découpe des mots sans espace), `split_word`,
  `layout_paragraph`, `Ui::paragraph_scrolled`, assainissement de `paragraph` ;
  module `tests` (5 tests synthétiques, quatre résolutions).
- `docs/progress/ui-art06.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD` → base
  `d10edf89c928475172659ac1a133a4eec64cefe1`.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_text::tests`
  → 5 passed, 0 failed.
- `bash tools/agent.sh env cargo test --locked -p reborn-app tutorial`
  → 7 passed, 0 failed (dont `tutorial_keeps_text_and_actions_in_panel`).

## Limites

- Pas de Ghidra ni de capture : l’interligne, la ligne de base et le seuil
  lisible restent des replis documentés ; aucune comparaison visuelle.
- Les tests mesurent des largeurs synthétiques (10 unités par scalaire) ;
  aucune police réelle ni cache local n’est lu.
- Le rendu GPU des textes n’a pas été capturé ; la découpe verticale se limite
  aux lignes entièrement dans le cadre, sans scissor GL partiel.

## Prochain contrôle

Intégrateur : relancer `cargo test --locked -p reborn-app`, `./dev build` et
`./dev smoke` ; brancher `Ui::paragraph_scrolled` là où un texte long peut
déborder. ART07 (paramètres dynamiques) et les fiches de panneaux réutilisent
`layout_paragraph`.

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
