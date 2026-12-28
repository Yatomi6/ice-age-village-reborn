# ART05 — Mesure des glyphes (remise)

Remise du 28 décembre 2026, base `ca009876a6d8958d786e510cbf0c212f5fac08af`,
branche `agent/ui-lot-art02-art05`, worktree isolé. Écriture limitée à
`crates/reborn-render/src/text.rs` et à cette note. Travail sans Ghidra, sans
comparaison ni estimation sur capture, et tests sur atlas synthétique sans
cache.

## Décision et méthode

Comparaison du moteur de texte (`Font::line_width` et `Font::paint`) avec la
note [25](../../../research/25-glyph-mapping.md) et
[37 §Correspondances](../../../research/37-reborn-render.md) : avances lues
par frame (marqueur FModule, `research/25`), frame 2 = espace
(`tools/glyph_mapping.py:116`, `map_latin_atlas`), repli `fold_char` pour un
caractère accentué absent, règle ASCII pour un caractère absent de la table,
et espace ou caractère absent tracés sans quad.

**Aucun défaut n’a été établi dans le périmètre.** La largeur mesurée et le
déplacement émis concordent par construction : `line_width` somme les mêmes
avances que `paint` applique au stylo. Les six situations demandées par la
fiche sont couvertes par de nouveaux tests de régression ; le test existant
`tests::glyphs_first_match_exact_before_fold_and_centered_lines`
(`reborn-render/src/tests.rs`) est cité pour la correspondance exacte avant
repli. Aucun changement de comportement n’est introduit.

## Constats

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Espace (frame 2, avance 4 ; `gap` 10) | `compose` → `Font::paint` | `glyph`, `advance`, `line_width` | Table de mapping et avances par frame (`research/25`) | Avance de la frame 2, aucun quad ; `line_width("a b")=18` | `line_width(" ") = 4` ; deux quads en `x = 100` et `110` (6 + 4) | Élevée (test `spaces_advance_without_drawing`) |
| `é` absent du mapping, `e` présent (frame 7, avance 9) | idem | `glyph` (exact puis `fold_char`) | `reborn_formats::font::fold_char` | Repli sur la lettre de base, même avance et même quad | `line_width("é") = line_width("e") = 9` ; quad unique en `x = 100` dans les deux cas | Élevée (`accented_characters_fall_back_to_the_base_glyph`) |
| Chiffres `1` (frame 5, avance 5) et `2` (frame 6, avance 7) | idem | `advance`, `line_width` | Frames ASCII `cp − 30` (`research/25`) | Avance par chiffre ; `line_width("12")=12` | 12 ; quads en `x = 100` et `105` | Élevée (`digits_use_their_frame_advance`) |
| Caractère absent `Z` | idem | `glyph` (retour `None`), `advance` | Avance de secours `gap` | Avance `gap`, aucun quad ; `line_width("aZb")=24` | 10 pour `Z` ; aucun quad pour `Z` ; quads en `100` et `116` pour `aZb` | Élevée (`absent_character_advances_by_the_gap_and_draws_nothing`) |
| Trois alignements sur `ab` (largeur 14), origine `(100, 50)` | `compose` → `Font::paint` | `Align::Left/Center/Right`, `line_width` | Origine de l’item et avances | Débuts `100`, `93`, `86` ; fin du tracé = début + largeur | Quads en `[100, 106]`, `[93, 99]`, `[86, 92]` ; fin (dernier quad + avance 8) égale `début + 14` à `1e-6` | Élevée (`the_three_alignments_agree_with_the_measured_width`) |
| Item à l’échelle `[2, 1]`, texte centré | idem | `paint` (`pen * scale`) | `Item::scale` | Centre et avances mis à l’échelle sans dérive | Premier quad en `100 − 14`, second à `+ 12` | Élevée (`scale_multiplies_pen_positions_consistently`) |

Point ouvert, hors correction : `line_width` mesure une chaîne entière, y
compris les caractères `\n` et `\r`, alors que `paint` découpe par
`str::lines()` et centre chaque ligne séparément. Les appelants du client
passent des libellés d’une ligne (vérifié par lecture de `ui_reborn`,
`ui_hud`, `menu`, `scene_ui`, `textures`) ; la largeur d’un paragraphe
multiligne relève d’ART06 (longueur des paragraphes et interlignes). Aucun
site `main.rs` à brancher.

## Fichiers modifiés

- `crates/reborn-render/src/text.rs` : module `tests` ajouté (atlas synthétique
  `BspriteHeader` à frames `2..`, mapping `Some`, avances par frame, `gap`
  10, `Viewport` identité) ; six tests listés ci-dessus. Code de production
  inchangé.
- `docs/progress/ui-art05.md` : cette note.

## Commandes réellement exécutées

- `git status -sb` / `./dev agent conflicts --mine` → branche propre,
  `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-render` →
  **29 passed, 0 failed**, dont les 6 nouveaux tests `text::tests::*`.
- `rustfmt --edition 2021` sur les deux fichiers modifiés → aucune différence.
- `./dev build` et `./dev smoke` exécutés dans le lot (après les deux fiches) :
  build OK, smoke 120 images mode 0, sortie nulle. Aucun rendu de texte n’a
  été visualisé.

## Limites

- Pas de Ghidra ni de capture : la conformité d’origine des avances, du repli
  et du `gap` reste celle des notes 25 et 37 (confiance élevée sur les
  indices, moyenne sur le repli ASCII hors `1_000`).
- L’atlas synthétique ne reprend ni les glyphes réels ni les avances du cache ;
  aucune donnée propriétaire n’entre dans Git.
- Le comportement multiligne n’est pas couvert ; ART06 en est destinataire.

## Prochain contrôle

ART06 doit définir la largeur d’un paragraphe (par ligne ou par bloc) avant de
brancher l’interligne ; ART07 réutilise `glyph`/`advance` pour les paramètres
dynamiques.
