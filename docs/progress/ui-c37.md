# C37 — Composants, images et typographie

Branche `agent/ui-c37`, base `664f3f31bcc41e2c0aa4cc0b82d3306538864be6` (main
propre). Prérequis C36 (`0eacb49`, branche `agent/ui-c36` à `91569ada`)
vérifié ancêtre de `HEAD` ; ses interfaces (`Window`, `Detail`, `Back`,
`Navigation`, `PointerEvent`, `PointerOutcome`, `ScreenMap`,
`DRAG_THRESHOLD`) et ses 11 tests sont conservés. C22 (`bf70180`), C34
(`6253eec`) et C72 (`0ae416d`) sont aussi ancêtres. Aucune autre tâche lancée,
aucune session Ghidra, aucun cache local écrit.

## Périmètre livré

- `crates/reborn-app/src/ui_reborn.rs` :
  - section C37 : `MIN_LABEL_SCALE`, `label_scale`, `fit_label`,
    `wrap_label`, `replace_missing_glyphs`, `Clip`, `ClipStack` ;
  - `surface_metrics` (rayon/contour bornés à la taille du cadre), utilisé par
    `surface` ;
  - 5 tests neufs.
- `crates/reborn-app/src/textures.rs` :
  - `contained_rect` (image contenue, ratio conservé, centrée) utilisé par
    `Sprite::contained` ;
  - `part_transform` + `PartTransform::bounds` (pivots/rotation des modules
    de frame) utilisés par `Skin::hud_frame` ;
  - `tint_color` (teinte de repli canal par canal) utilisé par
    `Skin::control` ;
  - 5 tests neufs.
- `docs/progress/ui-c37.md` : cette note.

Aucun autre fichier modifié.

## Décisions, défauts corrigés et provenance

| Sujet | Décision / correctif | Provenance | Confiance |
|---|---|---|---|
| Échelle de libellé | `label_scale` réduit jusqu'à un plancher `MIN_LABEL_SCALE = 0.55` au lieu de 0 ; au plancher, le texte est tronqué par `fit_text` (main.rs) via `fit_label` | convention client ; aucune constante lue dans l'original | basse (plancher à confirmer sur capture) |
| Chaîne longue / nombre large | `wrap_label` coupe aux espaces, garde les sauts explicites, laisse un mot trop large seul | rendu texte existant (`Font::line_width`, `fit_text`) | élevée (comportement testé) |
| Texte accentué | réutilise le repli `fold_char` déjà intégré (C3/F1) : `é→e`, `É→E` ; test de non-régression avec police synthétique | `reborn_formats::font::{fold_char, glyph_frame}` | élevée (code + test) |
| Glyphe absent | la police ne dessine rien et avance du `gap` ; `replace_missing_glyphs` fournit le repli localisé (jamais de chaîne en dur) | `reborn-render/src/text.rs` | élevée (test) |
| Taille minimale des cadres | `surface_metrics` borne rayon et contour à `w/2`,`w/4` : plus de corps négatif sur un cadre de 1 px | mesures V3/V5 (`research/63`) ; plafonds `radius ≤ 16`, `stroke ≤ 4` inchangés | élevée (test) |
| Clips imbriqués | `ClipStack` : `push` intersecte, `pop` restaure ; deux clips imbriqués + deux `pop` rendent le clip initial | clip de colonne `ui_hud` (`research/63` fiche 57) | élevée (modèle testé), application GL **à intégrer** |
| Zones de touche | un contrôle en pourcentage de scène reste atteignable sur 938×522, 1280×720, 3440×1440 ; la zone suit l'échelle uniforme de `Viewport::hud` | `ScreenMap` (C36) + `Viewport::hud` | élevée (test) |
| Pivot des modules miroirs | **défaut corrigé** : la rotation d'un module flag 4 partait d'une boîte décalée de `(w−h)/2` sur les modules non carrés ; désormais la rotation se fait autour du centre de la boîte du module | `module_placement`, `research/63 §Rendu` | élevée sur la géométrie, rendu **non vu** |
| Transparence de repli | **défaut corrigé** : `Skin::control` sans atlas lisait `tint.a * tint.r` comme alpha ; `tint_color` multiplie chaque canal par la teinte | code courant | élevée (test), rendu **non vu** |
| Densité / filtre | règle inchangée : atlas `1_*` en `Nearest`, autres en `Linear`, y compris noms `N.pak_MMM` | `filter_mode` existant | élevée (test) |

## Tableau des cas de recette

| # | Cas | Chemin d'accès | Action / jeu synthétique | Attendu | Observé (test) | Verdict |
|---|---|---|---|---|---|---|
| 1 | Texte accentué | `ui_reborn::tests::missing_glyph_keeps_the_pen_and_takes_the_fallback` | police synthétique, `glyph('é')`, `glyph('É')`, largeurs | `é→e`, `É→E`, largeur égale à la base | conforme | vérifié |
| 2 | Chaîne longue | `accented_text_and_large_numbers_wrap_without_loss` | `wrap_label` sur 31 caractères, largeur 70 | chaque ligne ≤ 70, texte reconstitué | conforme | vérifié |
| 3 | Glyphe absent | même test que 1 | `glyph('€')`, `line_width("€€")`, `replace_missing_glyphs("1€")` | aucun dessin, avance `gap`=12 pour 2, repli localisé `?` | conforme | vérifié (modèle) ; repli **non branché** dans le rendu |
| 4 | Nombre large | même test que 2 | `wrap_label("1234567890 9876543210")`, `fit_label("123456789", 40)` | deux lignes distinctes ; troncature `...` dans 40 px | conforme | vérifié |
| 5 | Taille minimale | `labels_shrink_to_the_minimum_then_truncate`, `frame_metrics_keep_a_visible_body_at_minimum_size` | `available` = 50, 20, 1 ; cadres 1×1 à 400×300 | échelle bloquée à 0.55, texte tronqué ou vide ; aucun corps négatif | conforme | vérifié |
| 6 | Deux clips imbriqués | `nested_clips_restore_the_initial_clip` | base 1280×720, clips (100,50,400,300) puis (200,100,800,600), 2 `pop` | intersection (200,100,300,250) ; deux `pop` rendent le clip initial ; clip hors zone vide ; `pop` sur pile vide garde la base | conforme | vérifié (modèle) ; scissor **à intégrer** |
| 7 | Zones de touche après redimensionnement | `touch_zones_follow_window_resize` | zone 18 %×7,5 % sur 938×522, 1280×720, 3440×1440 ; zone 0,5 % | centre et coins touchent, extérieur non ; largeur proportionnelle à l'échelle uniforme ; letterbox sans clic (C36) | conforme | vérifié ; parcours réel **à intégrer** |
| 8 | Cadres / jauges / badges | `nine_slice_keeps_corners_fixed_and_fills_the_center`, `nine_slice_stays_valid_at_minimum_size`, `contained_images_keep_aspect_ratio_and_stay_centered` | découpe 9 pièces, image 40×30 dans 200×80 | coins fixes, centre étiré, aire couverte exacte en 1×1 ; ratio conservé, image centrée | conforme | vérifié (géométrie) |
| 9 | Boutons / onglets | `measured_palette_and_button_states` (C36, préservé) | états normal/survol/appui/refusé | couleurs distinctes par état | conforme | vérifié |
| 10 | Pivots | `mirrored_parts_rotate_around_a_centered_pivot` | module 40×30, échelle 2, flag 4 ; flags 1/2/3 ; échelle 0 | boîte tournée 60×80 centrée sur le pivot ; flags 1/2 sans rotation ; taille jamais négative | conforme après correctif | vérifié (géométrie), rendu **non vu** |
| 11 | Transparence | `fallback_tint_multiplies_every_channel_not_the_red_into_alpha` | teinte blanche, alpha 0.5, teinte 0.5, teinte nulle | alpha multiplié, trois canaux suivent, teinte nulle invisible | conforme après correctif | vérifié (calcul), rendu **non vu** |
| 12 | Densité / filtre | `bitmap_font_atlas_density_keeps_nearest_after_pak_normalisation` | `1.pak_000.png`, `1.pak_001.bin`, `24.pak_004.png` | `Nearest`, `Nearest`, `Linear` | conforme | vérifié |
| 13 | Défilement | `Clip` / `ClipStack` | clip de colonne puis clip de liste | la liste défilée reste dans le clip de colonne, restauration au `pop` | modèle testé, aucun appelant | partiel (modèle) |
| 14 | Rendu 1:1 sur capture | client complet | 1280×720, 938×522, format large | comparaison à la référence fournie | aucun cache/asset dans ce worktree (`ui font 1_000 not loaded`), smoke sans rendu | non vérifié |

Cas sans objet dans ces modules : paiement, réseau, sauvegarde (aucune
simulation déplacée dans le rendu) ; barre de progression animée (état fourni
par `reborn-core`, dessin `ui_hud` hors périmètre).

## Commandes réellement lancées

- `git status -sb`, `git rev-parse HEAD` : propre, `HEAD =
  664f3f31bcc41e2c0aa4cc0b82d3306538864be6`.
- `rustfmt --edition 2021` sur les deux fichiers Rust touchés uniquement.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : **139 réussis,
  0 échec** (10 tests neufs C37 inclus, 11 tests C36 préservés).
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_reborn.rs` ni `textures.rs` (les avertissements
  restants sont préexistants : `reborn-formats`, `reborn-core`,
  `reborn-render`, `ui_tutorial`).
- `./dev build` : succès (2 avertissements `dead_code` préexistants,
  `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, 1280×720, `render: 120 frames 920.3 FPS`,
  sans cache utilisateur (`ui font 1_000 not loaded`, audio muet). Le smoke ne
  valide pas le parcours ni la typographie réelle.
- `./dev agent check` : voir section Remise (résultat en fin de note).

Échecs rencontrés : deux attentes de test erronées corrigées au premier essai —
`glyph('É')` se replie sur `E` (casse conservée par `fold_char`), et un format
large suit l'échelle uniforme en hauteur (`min(w/938, h/522)`), pas `w/938`.

## Limites et réserves

- **Rendu non visualisé** : aucun cache d'assets dans ce worktree ; les
  correctifs de pivot et de teinte de repli sont prouvés par calcul, pas par
  capture. La comparaison 1:1 à une référence reste à faire (cas 14).
- **Non branché** : `ClipStack` (remplacement de `ui_hud::action_clip`),
  `label_scale`/`fit_label`/`wrap_label` (appelants de `main.rs`),
  `replace_missing_glyphs` (repli localisé). `main.rs` et `ui_hud.rs` sont
  hors périmètre C37.
- `MIN_LABEL_SCALE = 0.55` est une convention client, sans constante décodée.
- Le smoke test synthétique ne valide ni les zones tactiles réelles ni la
  typographie du cache.

## Branchement à intégrer dans `main.rs` et `ui_hud.rs`

1. **Typographie** — appelants : `balance` (l. ~180 de `ui_reborn.rs`),
   `Ui::panel` et les panneaux R6 de `main.rs` qui appellent `hud_label_scale`.
   Remplacer `hud_label_scale(width, available, preferred)` par
   `ui_reborn::label_scale(width, available, preferred, ui_reborn::MIN_LABEL_SCALE)`
   (même signature à un argument près ; entrées : largeurs en pixels de
   référence ; sortie : `f32` ≥ plancher). Multi-lignes : `wrap_label(text,
   max_px, scale, &|s| font.line_width(s)) -> Vec<String>`, puis `fx` et
   `Align::Left` par ligne. Repli des glyphes absents :
   `replace_missing_glyphs(text, |c| font.glyph(c).is_some(), repli)` où
   `repli` vient de `.LANG` (`MessageQuestionMark`). Erreur : aucune (fonctions
   totales) ; cas vide rend `Vec::new()` / chaîne vide.
2. **Défilement / découpe** — appelant `ui_hud::draw` (bloc 10, l. 811-863).
   Remplacer `action_clip(Some(rect))` / `action_clip(None)` par
   `let mut clips = ui_reborn::ClipStack::new(screen_width(), screen_height());`
   puis `clips.push(ui_reborn::Clip::from_rect(clip_rect))` pour la colonne et
   `clips.push(...)` pour la liste, `clips.pop()` aux sorties, et appliquer
   `clips.current().rect()` (pixels physiques, `* dpi`) au scissor GL. Deux
   niveaux imbriqués doivent rendre le clip initial après deux `pop`.
3. **Test de bout en bout attendu** (lot d'intégration) : ouvrir Aide →
   Options, vérifier qu'un libellé long est tronqué avec `...` et non rétréci
   sous 0,55 ; faire défiler une liste deux fois imbriquée puis revenir et
   vérifier que la colonne d'actions redessine hors clip ; redimensionner
   938×522 → 1280×720 → 3440×1440 et cliquer le centre de chaque bouton du HUD
   (aucun clic dans le letterbox). Tant que ces parcours ne passent pas sur le
   client, l'intégration reste **à intégrer**.

## Remise

Deux commits par responsabilité : `dfa6476` (textures : pivots, teinte,
images, tests) puis `601a373` (ui_reborn : typographie, clips, zones +
note). `./dev guard` et `./dev agent check` verts (143 tests Python et suite
Rust OK, Clippy sur la base). Zéro chemin partagé signalé par
`./dev agent finish`. Aucune fusion, aucun push.

## Prochaine vérification

1. Intégrer les branchements 1-2, relancer `./dev build`/`./dev smoke` avec un
   cache local, puis comparer les captures 1280×720, 938×522 et un format large
   à la référence fournie (cadres, boutons, onglets, jauges, badges, texte).
2. Confirmer à l'écran le pivot des modules flag 4 non carrés (HUD) et la
   teinte de repli sans atlas.
3. Relever le plancher typographique réel sur capture (0,55 reste une
   hypothèse) et consigner la provenance.
