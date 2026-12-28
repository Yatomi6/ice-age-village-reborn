# SRC02 — Inventaire des éléments de remplacement (remise)

Remise du 28 décembre 2026, base `c09a03ccb1468909561b3a03d40b657f5154f48f`,
branche `agent/ui-src02`. Enquête en lecture seule sur les trois fichiers du
périmètre ; seule cette note est écrite. Aucun code Rust, manifeste, CI, fiche,
board, `PROGRESS.md`, `research/**`, asset, sauvegarde ou secret n'est modifié.

## Décision et méthode

Recensement statique des formes dessinées à la main, icônes fixes, polices de
secours et intitulés absents dans `textures.rs`, `ui_reborn.rs` et `ui_hud.rs`,
puis remontée des appelants en lecture seule (surtout `main.rs`, `scene_ui.rs`,
modules de panneaux). Travail sans Ghidra, sans comparaison ni estimation sur
capture. Chaque constat indique entrée, appelant, fonction, origine de la
donnée, état attendu, résultat mesuré et confiance. Les sources absentes
restent ouvertes.

Classification employée :

- **cache absent** : la ressource ou le fichier local manque, le client prend
  un repli visible ou silencieux ;
- **choix client** : tracé, couleur, échelle, arrondi ou masque décidé par le
  client sans valeur décodée ;
- **source inconnue** : ressource ou comportement d'origine non rapproché dans
  la documentation disponible ; le point reste ouvert.

Confiance : élevée sur le comportement Rust et les comptages de code,
moyenne sur les correspondances de modules déclarées « inspection visuelle »
(`textures.rs`), faible sur l'identité visuelle sans source décodée.

## Fichiers lus

- `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/developpement.md`,
  `docs/orchestration.md`, `docs/progress/board.md`,
  `docs/progress/tasks/ui/COORDINATION.md`, `docs/progress/tasks/ui-src02.md`.
- `research/75-audit-dossiers-ui.md`, `research/05-bsprite-v5.md`,
  `research/25-glyph-mapping.md`, `research/68-hud-1to1.md`.
- `docs/progress/ui-src03.md`, `docs/progress/ui-src04.md` (format de remise et
  réserves HUD), `docs/infrastructure.md` (touches de diagnostic).
- Périmètre, lecture seule : `crates/reborn-app/src/textures.rs`,
  `crates/reborn-app/src/ui_reborn.rs`, `crates/reborn-app/src/ui_hud.rs`.
- Appelants, lecture seule : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/scene_ui.rs`, `crates/reborn-app/src/ui_menu.rs`,
  `crates/reborn-app/src/ui_shop.rs`, `crates/reborn-app/src/ui_nursery.rs`,
  `crates/reborn-app/src/ui_minigames.rs`, `crates/reborn-app/src/ui_quests.rs`,
  `crates/reborn-app/src/ui_tutorial.rs`, `crates/reborn-app/src/ui_completion.rs`,
  `crates/reborn-app/src/ui_vip.rs`, `crates/reborn-render/src/text.rs`.
- `.gitignore` et `tools/infra/guard.py`.

## Commandes réellement exécutées

- `git status -sb`, `git rev-parse HEAD` → branche `agent/ui-src02`, base
  `c09a03ccb1468909561b3a03d40b657f5154f48f`, arbre propre.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` → **265 passed,
  0 failed, 1 ignored**.
- Contrôle de présence en lecture seule dans `~/iav-cache` : `textures/`
  contient `1_000.png`, `17_000.png`, `24_004.png`, `30_003.png` ;
  `meta/` contient les `.bin` correspondants ; `fonts/glyph-map.json` est
  présent ; `title-logo.png` est absent.
- Aucun `./dev build` ni `./dev smoke` : le périmètre est en lecture seule et
  aucun code client n'est modifié.

## Vue d'ensemble par écran et déclencheur

| ID | Écran | Déclencheur | Substitution (fichier:ligne) | Classification | Tâche destinataire |
|---|---|---|---|---|---|
| S01 | Village (HUD) | HUD dessiné (`panel_shown` nul, pas d'arcade/modale) ; survol/clic avatar | `skin.profile_icon` : cercle `SKYBLUE` + module 32 (`ui_hud.rs:655`, `textures.rs:353`) | source inconnue + choix client | HUD02, HUD03 |
| S02 | Village (HUD) | HUD dessiné ; bouton VIP | `hud_frame(110)` puis `skin.vip` : module 472 + disque `GOLD`, disque magenta, 3 triangles blancs (`ui_hud.rs:504,580`, `textures.rs:361`) | source inconnue + choix client | HUD04 |
| S03 | Village (HUD) | HUD ; STUFF ouvert (`tools_open`) | fond du tiroir droit : `surface(clip, aspect bleu, WHITE)` ; échelle 0,88 des actions (`ui_hud.rs:872,889`) | source inconnue + choix client | HUD09, ART04, GEO08 |
| S04 | Village (HUD) | HUD ; GOALS ouvert (`goals_open`) | raccourci journal : `ui_reborn::button` (rectangle + contour) + titre de quête (`ui_hud.rs:660-687`) | choix client (adaptation locale) | HUD08 |
| S05 | Village (HUD) | F2 (`show_debug_hud`, `ui_hud.rs:769-855`) | zoom ± : `button` + `draw_line` ; plein écran : `draw_rectangle_lines` ; pied et jauge : rectangles verts + `%` | choix client (héritage hors P=0) | HUD07, HUD10, EXT02 |
| S06 | Tous panneaux et écrans (boutique, quêtes, nurserie, collections, succès, déblocages, statut, VIP, événements, aide, options, guide, tutoriel, mini-jeux, complétion, chargement) | Ouverture / hover / appui / focus | `surface`, `rounded`, `surface_metrics`, `draw_panel` : cadre arrondi, ombre, contour, rayon `0,12×h`, contour `0,025×h` (`ui_reborn.rs:123-170`) | choix client + source inconnue | ART04 |
| S07 | Tous panneaux | Bouton d'action (`action`) | `action` / `action_color` : cadre `surface` + bande de reflet `0,22×h` ; couleurs d'état mesurées R12 (`ui_reborn.rs:172-208`) | choix client | GEO08, ART04 |
| S08 | Tous panneaux | Fermeture (bouton croix) | `close_disc` / `draw_close` : disque blanc + disque rouge + croix en deux `draw_line` (`ui_reborn.rs:213-232`) | source inconnue + choix client | GEO08, ART04 |
| S09 | Tous écrans, contrôles `scene_ui` cliquables | Écran ≠ Village (ou Aide) avec `font` | `skin.control` : `24_004` module 471 en nine-slice + teinte d'état ; repli rectangle (`scene_ui.rs:506`, `textures.rs:341`) | source inconnue + choix client | GEO08, ART01 |
| S10 | Panneaux avec bourse, village (bulles, fiche de contexte), mini-jeux | Affichage d'un coût ou d'une récompense | `skin.currency` : module 2 (gland) ou 467 (pièce) contenu dans `3,2×r` ; repli `draw_circle` (`textures.rs:396`; `ui_reborn.rs:89`; `scene_ui.rs:1273,1364`; `ui_shop.rs`; `ui_nursery.rs`; `ui_minigames.rs`) | module à valider + choix client (repli) | HUD06, BOUT04, ART01 |
| S11 | Village (monde) | Sol visible sans extension `ground`/`background` | `skin.ground` : `17_000` module 12 répété ; repli `false` → deux triangles `draw_triangle` neige (`main.rs:5124-5139`, `textures.rs:296`) | source inconnue (repli) + choix client | VIL07, ART02 |
| S12 | Titre et chargement | Écran `Loading` / `Title`, `ui_font` absent ou présent | `loading_background` : module 2 de `30_003` + voile `draw_rectangle` ; logo PNG libre optionnel ; titre/prompt texte ; repli `draw_text` macroquad (`textures.rs:218-314`, `main.rs:3621-3700`) | cache absent + source inconnue | EXT01, ART08 |
| S13 | Tous écrans texte | `1_000` ou `glyph-map.json` absent, glyphe absent | `RenderFont::glyph` → `fold_char` puis règle ASCII ; `renderable` remplace par `MessageQuestionMark` ou supprime ; `Skin::title` repli macroquad ; HUD sans police = aucun texte (`ui_hud.rs:958`, `ui_reborn.rs:315,850`, `main.rs:318,535,3124`) | cache absent + choix client | ART05, ART07 |
| S14 | Tous écrans localisés | Clé `.LANG` absente ou vide | `localized` rend `None` ; `draw_localized` n'écrit rien (GOALS, STUFF, VIP, 5 actions, noms) ; `hud_name` replie sur `MessageHUD_Name` (`ui_reborn.rs:315`, `ui_hud.rs:415,926`) | cache absent / source inconnue | ART07, HUD05 |
| S15 | Village (HUD) | HUD dessiné | `hud_frame` : frames fixes 539/110/3/269/64/1/45/312/271/272/187/189/20/21/489/6/5/51…47/318…314 ; `FillRect` → rectangle ; autres modules ignorés (`textures.rs:438-465`, `ui_hud.rs:503-900`) | source inconnue (silencieux) + cache absent | ART01, ART08, HUD01 |
| S16 | Village (HUD) | HUD dessiné ; textes | Ombre de texte dessinée : deux passes décalées `(1,1)` noir alpha/3 (`ui_hud.rs:992`) | choix client / décodé | HUD05, HUD07 |
| S17 | Village (HUD) | HUD dessiné ; soldes | Aucun `skin.currency` dans `draw_hud` : icônes supposées portées par la frame 3 (`ui_hud.rs:602`, commentaire) | source inconnue (à confirmer) | HUD06 |
| S18 | Tous écrans (rendu atlas) | Chargement et échantillonnage des atlas | `filter_mode` : Nearest pour `1_*`, Linear sinon ; `sample_rect` demi-texel ; `prepare` clé magenta seulement en `0x4444` ; `nine_slice` marge `0,22×min` ; drapeau 4 = quart de tour (`textures.rs:4,14,39,107,127`) | choix client | ART02, ART03, ART04 |

## Constats détaillés

### S01 — Avatar / médaillon du HUD

- **Entrée** : `HudLayout::avatar` (fiche 95, 102×102), atlas `24_004`.
- **Appelant** : `main.rs` → `ui_hud::draw_hud` l. 655 ; `ui_hud.rs` l. 656
  dessine ensuite la frame 187/189.
- **Fonction** : `textures::Skin::profile_icon` l. 353 ; module 32 de `24_004`.
- **Origine de la donnée** : cercles et module choisis par le client ; commentaire
  « silhouette neutre tant que le profil ne fournit pas un identifiant de
  portrait vérifié » ; `research/68 §10` laisse 200/201/202 en confiance basse.
- **État attendu (source)** : portrait et cadre d'origine ; identité non établie.
- **Résultat mesuré** : sous la frame 187/189, un disque `SKYBLUE` de rayon
  `0,34×largeur` puis, si le module 32 est résolu, une image contenue à `0,49`.
  Sans atlas, seul le disque apparaît. Aucun diagnostic n'est émis.
- **Confiance** : élevée sur le code ; faible sur l'identité visuelle.
- **Suite** : HUD02 (portrait et médaillon), HUD03 (badge sous le portrait).

### S02 — Emblème et plaque VIP du HUD

- **Entrée** : `HudLayout::vip` / `vip_label`, `24_004`, clé `VIP_Title_VIP`.
- **Appelant** : `ui_hud::draw_hud` l. 504 (`hud_frame(110, …)`) puis l. 580
  (`skin.vip`).
- **Fonction** : `Skin::vip` l. 361 ; module 472, disques `GOLD` et
  `(115,40,89)`, trois triangles `WHITE`.
- **Origine** : `research/68 §4` documente les fiches 61/68 (frames 110/349 et
  473) ; le module 472 et l'emblème triangulaire ne sont pas rapprochés.
- **État attendu** : plaque et emblème VIP d'origine.
- **Résultat mesuré** : frame 110 dessinée, puis plaque 472 et emblème dessiné
  à la main recouvrent la zone ; le libellé n'apparaît que si la clé existe.
- **Confiance** : élevée sur le code ; faible sur l'identité.
- **Suite** : HUD04 (plaque et emblème VIP), ART08 pour l'image absente.

### S03 — Fond du volet droit et échelle des actions

- **Entrée** : `HudLayout::actions_clip`, état `tools_open`.
- **Appelant** : clic sur STUFF ou raccourci (bascule `hud_tools`), puis
  `ui_hud::draw_hud` l. 866-903.
- **Fonction** : `ui_reborn::surface` sur `clip_rect` ; `skin.hud_frame` avec
  origine `/0,88` et échelle `×0,88` ; `draw_localized` par action.
- **Origine** : commentaire « ressource non décodée dans C27, skin actuel » ;
  `research/68 §9-§10` : fond de tiroir/colonne non identifié (500/501/903 en
  confiance basse).
- **État attendu** : fond de colonne d'origine et icônes aux dimensions des
  fiches 87/85/83/99/91 (99×88).
- **Résultat mesuré** : cadre arrondi bleu `(27,139,186,250)` ; les 5 frames
  d'action sont réduites à 88 % (`layout.scale × 0,88`) tout en gardant la
  position ; libellés absents si clé `.LANG` absente.
- **Confiance** : élevée sur le code ; source et facteur 0,88 non prouvés.
- **Suite** : HUD09 (volet droit et raccourcis), GEO08 (dimensions d'actions),
  ART04 (cadre extensible).

### S04 — Raccourci du volet gauche (journal)

- **Entrée** : `HudLayout::journal`, état `goals_open`.
- **Appelant** : clic GOALS (`hud_goals`) puis `ui_hud::draw_hud` l. 660-687.
- **Fonction** : `ui_reborn::button` (rectangle plein + contour + focus) ;
  `localized(lang, "MessageHUD_Quest")` et `quest_title`.
- **Origine** : adaptation locale du client, aucune fiche `P=0` ne porte ce
  raccourci (`research/68 §7-§9`, `ui-src04.md`).
- **État attendu (client)** : panneau/tiroir gauche d'origine ; rôle et dessin
  de la fiche 39/53/54/55 encore ouverts.
- **Résultat mesuré** : rectangle bleu générique sans ressource de tiroir ;
  titre de quête absent si `quest_title` est nul.
- **Confiance** : élevée sur le code ; attendu inconnu.
- **Suite** : HUD08 (objectifs et volet gauche).

### S05 — Commandes et pied de diagnostic F2

- **Entrée** : `HudState::diagnostics = show_debug_hud`, bascule touche F2
  (`main.rs:4133-4135`, état posé l. 3985).
- **Appelant** : `main.rs` → `ui_hud::draw_hud` l. 769-855.
- **Fonction** : `ui_reborn::button` + `draw_line` pour zoom ± ;
  `draw_rectangle_lines` pour plein écran ; `draw_rectangle` pour pied et
  remplissage vert ; `draw_hud_text` pour le pourcentage.
- **Origine** : héritage C9/C20 hors fiches `P=0` (`research/68 §9` : zoom ±,
  plein écran et pied inexistants dans `P=0`).
- **État attendu** : comportement de diagnostic local documenté ; source
  d'origine non établie pour ces commandes.
- **Résultat mesuré** : trois boutons génériques et une jauge dessinés
  uniquement quand `diagnostics` est vrai ; ils consomment aussi des clics
  (`legacy_controls`, test `hud_hidden_diagnostics_do_not_consume_clicks`).
- **Confiance** : élevée (code et test) ; origine inconnue.
- **Suite** : HUD10 (états du HUD et fenêtres), HUD07 (jauge XP), EXT02 (aide).

### S06 — Cadres et panneaux dessinés (`surface`)

- **Entrée** : tout `draw_panel`/`surface` : panneaux plein écran (`Ui::panel`,
  `main.rs:2717-2745`), écran titre (piste et bandeau,
  `main.rs:3647-3668`), tutoriel, mini-jeux, boutique, quêtes, nurserie,
  collections, succès, déblocages, complétion, VIP, bourses (S10), volet droit.
- **Appelant** : environ 24 sites de rendu recensés (voir commande de lecture
  croisée) ; `ui_reborn::draw_panel` et appels directs.
- **Fonction** : `surface_metrics` l. 140, `surface` l. 148, `rounded` l. 123.
- **Origine** : commentaire « Aplats mesurés sur les PNG R12. Les rayons et
  reflets sont des approximations. » ; constantes `0,12`/`0,025` avec bornes,
  ombre `INK` à `0,48`.
- **État attendu** : cadres et fonds extensibles d'origine (source non
  rapprochée pour la plupart des panneaux ; `research/75` : géométrie, textes,
  atlas, ordre des couches non complets).
- **Résultat mesuré** : toute surface est un assemblage de 3 rectangles et 4
  disques avec ombre, contour et remplissage ; aucune image d'atlas n'est
  utilisée pour les cadres.
- **Confiance** : élevée sur le code ; identité visuelle non prouvée.
- **Suite** : ART04 (cadres et fonds extensibles), avec les propriétaires par
  écran (BOUT01, NUR01, QST02, COL01, EXT02…).

### S07 — Boutons d'action dessinés

- **Entrée** : `ButtonState` (survol, appui, focus) et `enabled`.
- **Appelant** : `ui_menu.rs:705` (`ui_reborn::action`) ; `action_color` aussi
  testé dans `ui_reborn`.
- **Fonction** : `action_color` l. 172 et `action` l. 184.
- **Origine** : palette `ICE/SHOP/GREEN/VIP/GOLD` déclarée mesurée sur captures
  R12 ; états et bande de reflet `0,22×h` sont des choix client.
- **État attendu** : bouton et états d'origine (couleurs/positions des états
  non décodées pour ces panneaux).
- **Résultat mesuré** : `surface` + rectangle de reflet blanc `0,18` quand
  actif et non appuyé ; aucun sprite ni libellé dans le composant.
- **Confiance** : élevée sur le code ; faible sur la conformité.
- **Suite** : GEO08 (états et dimensions des boutons), ART04 ; EXT02/BOUT07
  selon l'écran.

### S08 — Bouton de fermeture dessiné

- **Entrée** : rectangle du bouton, position souris, bouton gauche, alpha.
- **Appelant** : `ui_reborn::draw_close` l. 209 ; `scene_ui.rs:484`
  (`close_disc`) ; `ui_menu.rs:700`, `ui_minigames.rs:1005/1221/1333`,
  `ui_nursery.rs:995/1163`, `ui_quests.rs:1120/1177/1230/1286`,
  `ui_shop.rs:1607/1674/1790/1860`. (`ui_vip.rs` en a une copie locale.)
- **Fonction** : `close_disc` l. 213 : deux `draw_circle`, ombre `INK`, croix
  en deux `draw_line` ; couleurs rouge `RED`, `(255,71,35)`, `(176,0,0)`.
- **Origine** : aucune image de bouton fermer dans le périmètre ; tracé client.
- **État attendu** : bouton de fermeture d'origine ; source non établie.
- **Résultat mesuré** : disque et croix vectoriels, sans ressource BSPRITE ;
  réagit au survol et à l'appui gauche.
- **Confiance** : élevée sur le code ; source inconnue.
- **Suite** : GEO08, ART04 ; propriétaires des panneaux concernés.

### S09 — Habillage des contrôles `scene_ui` cliquables

- **Entrée** : éléments de `scene_ui::Scene`, `font`, `Screen`, état
  activé/focus.
- **Appelant** : `scene_ui.rs:488-506` (sauf Village, ou Aide) → `skin.control`.
- **Fonction** : `Skin::control` l. 341 : nine-slice du module 471 de `24_004`
  teinté ; repli `draw_rectangle` `(20,44,86,235)` teinté canal par canal ;
  `tint_color` l. 60.
- **Origine** : module 471 identifié par inspection visuelle ; repli client.
- **État attendu** : boutons et états de contrôle d'origine (aucune table
  d'états décodée dans ces fichiers).
- **Résultat mesuré** : plaque générique arrondie pour tous les boutons
  `scene_ui` ; si l'atlas manque, rectangle uni ; teinte `GRAY` désactivé,
  `LIGHTGRAY` appui, `WHITE` sinon.
- **Confiance** : moyenne sur le module ; élevée sur le comportement.
- **Suite** : GEO08, ART01 (validation des index de modules).

### S10 — Icônes de monnaie fixes et repli

- **Entrée** : booléen `acorn`, position, rayon, couleur de repli.
- **Appelant** : `ui_reborn::balances` l. 103 (`ui_shop.rs:1416`,
  `ui_nursery.rs:1024`), `scene_ui.rs:1273` (fiche contextuelle d'achat) et
  l. 1364 (bulles de collecte), `ui_shop.rs` (`draw_currency`), `ui_nursery.rs`,
  `ui_minigames.rs:789,799`.
- **Fonction** : `Skin::currency` l. 396 : module 2 (gland) ou 467 (pièce) de
  `24_004`, contenu dans `3,2×r` ; sinon `draw_circle` couleur de repli.
- **Origine** : IDs de modules « identifiés visuellement » (commentaire
  `textures.rs` l. 194) ; repli vectoriel client.
- **État attendu** : icônes d'origine de pièce et de gland ; correspondance
  fine module/icône à confirmer.
- **Résultat mesuré** : image contenue et centrée si le module existe ; disque
  coloré sinon, sans diagnostic ; `ui_nursery`/`ui_shop` réservent le carré
  `3,2×r`.
- **Confiance** : moyenne sur les modules ; élevée sur le repli.
- **Suite** : HUD06 (monnaies et boutons associés), BOUT04 (prix et icônes),
  ART01 pour l'index des modules.

### S11 — Sol du village

- **Entrée** : origine projetée `(ox, oy)`, échelle, fenêtre, extensions.
- **Appelant** : `main.rs:5124-5139` (rendu village) ; `Skin::ground` l. 296.
- **Fonction** : module 12 de `17_000` répété (largeur bornée 128..2048,
  hauteur min 32) ; rend `false` si absent.
- **Origine** : module 12 ; `research/05` documente `17_000` (1020×1212,
  18 modules, 58 frames) sans rôle des modules.
- **État attendu** : tuile de neige/terrain d'origine et raccords.
- **Résultat mesuré** : si le module existe, pavage ; sinon et sans extension,
  deux triangles `(226,237,247)` dessinés à la main sur la grille.
- **Confiance** : élevée sur le code ; moyenne sur le rôle du module.
- **Suite** : VIL07 (terrain et raccords de tuiles), ART02 (bords d'atlas).

### S12 — Écran titre et chargement

- **Entrée** : écran `Screen::Loading` puis `Screen::Title`, `ui_font`
  optionnel, `atlases`, `world`.
- **Appelant** : `main.rs:3621-3700` ; `Skin::title` l. 218,
  `loading_background` l. 270, `title_background` l. 279.
- **Fonction** : `30_003` module 2 en couverture (repli : fond uni
  `(16,34,58)` posé par `main.rs`) + voile `draw_rectangle(0,0.07,0.16,0.38)` ;
  logo `title-logo.png` optionnel ; si absent, titre texte `(255,244,214)` et
  invite `(180,220,255)` ; si `ui_font` ou `screen_view` manque, `draw_text`
  macroquad police par défaut.
- **Origine** : aucun logo BSPRITE vérifié (`textures.rs` l. 211) ;
  `title-logo.png` absent du cache local (contrôle de présence) ; module 2 de
  `30_003` non documenté comme décor de titre dans `research/05`.
- **État attendu** : décor, logo et polices d'origine du titre/chargement
  (`research/64` C72/C73/C74, EXT01).
- **Résultat mesuré** : fond forêt si `30_003` chargé, sinon fond uni ; logo
  absent → titre textuel ; sans police → texte en police système macroquad ;
  `skin.title(..., None, ...)` est appelé en `Screen::Title` sans police.
- **Confiance** : élevée sur le code ; source inconnue pour le logo/décor.
- **Suite** : EXT01 (titre et chargement), ART08 (images absentes et
  diagnostic), ART05 pour la police de secours.

### S13 — Polices de secours et glyphes manquants

- **Entrée** : texte localisé, `RenderFont`, `lang`, atlas `1_000`.
- **Appelant** : `main.rs:317-329` (`renderable`), `ui_reborn::replace_missing_glyphs`
  l. 850, `ui_hud::draw_localized` l. 926 et `draw_hud_text` l. 958,
  `Skin::title` l. 218 ; `reborn-render/src/text.rs:53-55` (`fold_char`).
- **Fonction** : table `fonts/glyph-map.json` → `1_000` ; repli `fold_char`
  (accent retiré), puis règle ASCII `frame = cp − 30` si la table manque
  (`research/25`) ; `renderable` remplace un glyphe inconnu par le caractère
  de `MessageQuestionMark` s'il est supporté, sinon le supprime ; sans
  `RenderFont`, `draw_hud_text` sort sans rien dessiner et `Skin::title`
  utilise `draw_text` macroquad.
- **Origine** : cache local (`glyph-map.json` et `1_000` présents localement),
  texte `.LANG`.
- **État attendu** : glyphes d'origine et chaîne complète ; le repli dégradé
  est documenté dans `research/25` (C3).
- **Résultat mesuré** : tous les textes HUD et panneaux sont absents sans
  `1_000` ; une clé contenant un glyphe non mappé affiche le caractère de
  remplacement ou perd le caractère ; les accents sont repliés sur la lettre de
  base si la table manque. Seul l'écran titre bascule sur une police de secours.
- **Confiance** : élevée sur le code et les tests (`missing_glyph_keeps_the_pen…`,
  `hud_name_counts_unicode_scalars…`) ; comportement original du repli non
  établi.
- **Suite** : ART05 (mesure des glyphes), ART07 (traductions et paramètres
  dynamiques), EXT01 pour le titre.

### S14 — Intitulés absents

- **Entrée** : clés `.LANG` : `MessageHUD_Name`, `MessageHUD_Quest`,
  `MessageHUD_Tools`, `VIP_Title_VIP`, les cinq clés de `HUD_ACTIONS`
  (`scene_ui.rs:112-118`), clés de panneaux (`scene_ui.rs:626,668`).
- **Appelant** : `ui_hud::draw_localized` l. 926, `hud_name` l. 415,
  `ui_reborn::localized` l. 315 ; `scene_ui` emploie aussi des libellés littéraux
  de repli (`Menu`, `VIP`) hors périmètre.
- **Fonction** : `localized` rend `None` si clé absente ou vide après
  `format_lang` ; `draw_localized` ne dessine alors rien ; `hud_name` tronque à
  7 scalaires Unicode + `...` et replie sur `MessageHUD_Name`.
- **Origine** : cache `.LANG` local ; aucune chaîne d'intitulé codée en dur
  dans le HUD (sauf repli de nom).
- **État attendu** : intitulé d'origine visible ; en cas de table `.LANG`
  incomplète, la conduite attendue (masquage, clé de secours) n'est pas
  documentée.
- **Résultat mesuré** : un libellé manquant disparaît sans message ; GOALS,
  STUFF, VIP et les cinq actions peuvent être vides ; le nom du village peut
  être vide si le profil et `MessageHUD_Name` manquent.
- **Confiance** : élevée sur le code ; moyenne sur l'attendu.
- **Suite** : ART07 (traductions et paramètres dynamiques), HUD05 (nom, étoile
  et niveau), HUD08/HUD09 pour les libellés de volets.

### S15 — Frames HUD fixes et modules ignorés

- **Entrée** : `24_004.bin` + `24_004.png`, indices de frame et d'origine
  logiques.
- **Appelant** : `ui_hud::draw_hud` l. 503-900 ; `Skin::hud_frame` l. 438.
- **Fonction** : `frame_parts` : seuls `Module::Image` et `Module::FillRect`
  sont rendus ; `Marker`, `Triangle`, `FiveBytes` sont ignorés ; frame ou atlas
  absent → `Vec` vide puis `false` silencieux ; `FillRect` → rectangle ARGB ;
  décalage `(flags >> 6) << 8` via `packed_index` et `module_placement`.
- **Origine** : `research/68 §10` (sprite 4 = `24_004`, élevée sur les bornes
  de frames) ; module 472 non documenté (S02).
- **État attendu** : frames listées au §8 de `research/68` pour HUD ; en cas de
  cache partiel, un diagnostic ou un repli explicite.
- **Résultat mesuré** : 16 appels de frame dans `draw_hud` ; sans `24_004`,
  aucun élément HUD n'est dessiné ; un module non image d'une frame HUD
  disparaît sans trace ; `skin.vip` superpose un module hors jeu de frames.
- **Confiance** : élevée sur le code ; moyenne sur les rôles de modules.
- **Suite** : ART01 (validation des index de modules), ART08 (images absentes
  et diagnostic), HUD01 (barre supérieure) et HUD02–HUD09.

### S16 — Ombre des textes HUD

- **Entrée** : position du stylo, teinte.
- **Appelant** : `ui_hud::draw_hud_text` l. 958 → `hud_text_passes` l. 992.
- **Fonction** : deux passes : `[x+1, y+1]` noir alpha `alpha/3`, puis `[x, y]`
  teinte.
- **Origine** : `research/63` (`542f48`, `5e0300`, `5e0050`) cité en commentaire
  comme élevé ; alignement centré interprété (M).
- **État attendu** : ombre d'origine.
- **Résultat mesuré** : décalage logique constant `(1,1)` et alpha tiers ;
  test `hud_shadow_precedes_text_in_logical_space`.
- **Confiance** : élevée sur le code ; moyenne sur l'interprétation.
- **Suite** : HUD05, HUD07 ; pas de correction identifiée.

### S17 — Icônes de solde dans la barre haute

- **Entrée** : `HudLayout::coins` / `acorns` (fiches 59/60), frame 3.
- **Appelant** : `ui_hud::draw_hud` l. 505 puis l. 601-614.
- **Fonction** : commentaire « Les icônes sont déjà dans la frame 3 » ; aucun
  appel `skin.currency` n'a lieu dans le HUD.
- **Origine** : fiche 5 / frame 3 = morceau droit de la barre haute
  (`research/68 §4`) ; sprites 200/201/202 (icônes ?) en confiance basse
  (`research/68 §10`).
- **État attendu** : icônes pièce et gland d'origine à côté des soldes.
- **Résultat mesuré** : les soldes sont des textes seuls ; l'existence des
  icônes dans la frame 3 n'est pas démontrée par les notes ; sans ressource
  `24_004`, rien n'est dessiné.
- **Confiance** : faible sur la présence ; élevée sur l'absence d'appel dédié.
- **Suite** : HUD06 (monnaies et boutons associés), ART08.

### S18 — Conventions d'atlas et de découpe

- **Entrée** : noms d'atlas, rectangles de modules, formats `0x4444`/`0x8888`.
- **Appelant** : chargement et `Skin::*` ; `tests` de `textures.rs`.
- **Fonction** : `prepare` l. 4, `filter_mode` l. 14, `source` l. 26,
  `sample_rect` l. 39, `nine_slice` l. 107, `nine_slice_parts` l. 127,
  `part_transform` (drapeau 4 = quart de tour).
- **Origine** : conventions client ; seul `0x4444` reçoit la clé magenta ;
  `filter_mode` Nearest pour préfixe `1_`, Linear sinon ; marge nine-slice
  `0,22×min` arbitraire ; `sample_rect` retire un demi-texel par côté.
- **État attendu** : transparence, bords et pivots conformes à l'origine
  (transparence et bords non tranchés sans source décodée ; `research/05` note
  des points à confirmer sur la méta/queue et les atlas).
- **Résultat mesuré** : couvert par les tests `keyed_coverage_is_applied_once_only_to_4444`,
  `sprite_sampling_stays_within_texel_centers`, `mirrored_parts_rotate_around_a_centered_pivot`,
  `nine_slice_keeps_corners_fixed_and_fills_the_center`.
- **Confiance** : élevée sur le code ; moyenne sur la conformité.
- **Suite** : ART02 (transparence et bords d'atlas), ART03 (pivots, rotations
  et symétries), ART04 (cadres extensibles).

## Replis présents mais non atteints en production

Vérifiés par lecture des appelants (aucun site hors tests) :

| Élément | Fichier | Repli | Statut |
|---|---|---|---|
| `Skin::bar` | `textures.rs:326` | rectangle `(18,32,52,210)` | `#[allow(dead_code)]`, aucun appel |
| `Skin::plate` | `textures.rs:384` | `panel` ou rectangle | `#[allow(dead_code)]`, aucun appel |
| `Skin::button` | `textures.rs:406` | rectangle `ORANGE`/`BLUE` | `#[allow(dead_code)]`, aucun appel |
| `Skin::badge` | `textures.rs:421` | disque `BLUE` | `#[allow(dead_code)]`, aucun appel |
| `ui_reborn::panel` | `ui_reborn.rs:235` | `surface(ICE, WHITE)` | `#[allow(dead_code)]`, aucun appel |
| `ui_reborn::tab` | `ui_reborn.rs:266` | délègue à `button` | `#[allow(dead_code)]`, aucun appel |
| `ui_reborn::toast` | `ui_reborn.rs:292` | rectangle + contour | `#[allow(dead_code)]`, aucun appel |
| `ui_reborn::button` | `ui_reborn.rs:239` | rectangle + contour | atteint seulement par raccourci journal et diagnostic F2 (S04, S05) |

## Limites

- Pas de Ghidra ni de comparaison de captures : l'identité visuelle des
  substitutions, des cadres, des modules 32/472 et des icônes de monnaie reste
  non tranchée.
- Le cache local n'a été contrôlé que par présence de fichiers ; aucune image
  ni table `.LANG` n'est copiée ni publiée ici.
- Les rôles de modules `17_000` module 12, `30_003` module 2, `24_004`
  modules 2/32/467/471/472 reposent sur les commentaires du client, pas sur une
  correspondance décodée dans `research/` (sauf `24_004` comme atlas HUD).
- Aucun essai graphique (`./dev build`, `./dev smoke`, profil isolé) n'a été
  lancé : périmètre en lecture seule, aucun code client modifié. Aucun
  branchement `main.rs` n'est donc proposé ; seuls les propriétaires ci-dessus
  sont destinataires.

## Prochain contrôle

1. Confier S01/S02 à HUD02–HUD04 et S17 à HUD06 ; vérifier avec les fiches
   `P=0` déjà décodées si les modules 200–202, 472 et la frame 3 portent les
   icônes attendues.
2. Confier S03/S04 à HUD08/HUD09 et S05/S16 à HUD07/HUD10 ; mesurer les
   rectangles et échelles (facteur 0,88) par assertions, sans capture.
3. Confier S06–S09 et S18 à ART02/ART03/ART04/GEO08 ; trancher les marges
   nine-slice, la clé magenta et les états de bouton par une source décodée ou
   laisser ouvert.
4. Confier S10 à HUD06/BOUT04/ART01 et S11 à VIL07/ART02 ; valider les index de
   modules avant de retirer les replis.
5. Confier S12/S13/S14 à EXT01/ART05/ART07 ; tester les jeux sans cache
   (`1_000`, `glyph-map.json`, `.LANG`, `24_004` absents) pour vérifier qu'une
   source absente reste signalée et ne masque pas l'écran sans diagnostic.
6. Confier S15 à ART08 : ajouter un diagnostic distinct « atlas absent »,
   « frame absente » et « module non image ignoré ».
