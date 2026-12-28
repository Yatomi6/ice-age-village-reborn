# GEO04 — Correspondance entre dessin et clic

Audit et correction, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`, branche
`agent/ui-lot-geo03-geo04-geo08`, worktree `ui-lot-geo03-geo04-geo08`
(28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-app/src/scene_ui.rs` et cette note.
Aucun autre chemin modifié. Lectures sans écriture : `crates/reborn-app/src/ui_reborn.rs`,
`ui_hud.rs`, `main.rs`, `crates/reborn-render/src/scenes/mod.rs`,
`crates/reborn-render/src/layout.rs`, `docs/progress/ui-src01.md`,
`research/37-reborn-render.md`, `research/65-ui-socle.md`. Aucune session
Ghidra, aucune capture, aucune comparaison d'image.

---

## 1. Décisions et méthode

- **D1 — La capture d'appui tombe dès la sortie de cible.** `Rows::clicked`
  conservait `*captured` quand le relâchement n'avait pas de point (`click`
  absent après un glissement au-delà du seuil) : une capture périmée pouvait
  ensuite consommer un relâchement et déclencher une seconde action. La capture
  est désormais relâchée dès que le pointeur sort de toutes les lignes, et
  consommée dans tous les cas au relâchement.
- **D2 — L'appui capture, le relâchement active.** `Rows::clicked` n'active
  plus rien sur `PointerEvent::Down` (même si un appelant fournissait `click`) :
  une seule action par geste, cohérent avec `Gesture` (`main.rs`) et
  `Navigation::pointer` (`ui_reborn`).
- **D3 — Bornes incluses conservées.** `village_hit` et `Rows::hit` gardent la
  convention décodée `6642c0` (`>=` / `<=`, élevée) ; aucun changement de
  géométrie. L'écart avec `Scene::click` (bornes semi-ouvertes) est mesuré et
  transmis, pas tranché ici (module de rendu hors périmètre).

Constats (entrée, appelant, fonction, origine, attendu, mesuré avant, confiance) :

| # | Constat | Entrée | Appelant | Fonction | Origine | Attendu | Mesuré avant | Confiance |
|---|---|---|---|---|---|---|---|---|
| G1 | Capture conservée après un glissement hors cible | `Down` sur une ligne puis relâchement hors cible (`click = None`) | `main.rs:5640,5909,6059` | `Rows::clicked` | `PointerEvent` de `Gesture::read` | capture libérée, aucune action ultérieure | `*captured` restait `Some(selection)` ; un relâchement ultérieur sur la ligne renvoyait `Some(selection)` | élevée (test) |
| G2 | Deux activations possibles sur un même geste | `Down` suivi d'un `Up` rejoué | idem | `Rows::clicked` | `Gesture` | une seule action | `captured.take()` court-circuité par `click?` : la capture n'était pas consommée | élevée (test) |
| G3 | Bord droit et bas : HUD inclusif, scène semi-ouvert | clic exactement sur le bord d'un contrôle | `scene_ui::village_hit`, `Rows::hit` / `Controls::read` (`Scene::click`) | `Bounds` comparés | `6642c0` (élevée) vs `Scene::click` | convention unique | bord droit/bas accepté par `village_hit` et `Rows::hit`, refusé par `Scene::click` aux quatre résolutions (mesuré) | élevée (arithmétique) |
| G4 | Projection HUD et projection de scène divergent avec letterbox | fenêtre 1024×768 ou 1168×730 | `ui_hud::draw_hud` (`layout.px`) / `HudLayout::scene_rect` | `village_hit` (px) vs `village_layout` + focus (`scene_rect`) | `74409c` `s = H / hauteur_logique` (élevée) vs `Viewport::hud` (letterbox) | anneau de focus sur le bouton visible | 1024×768 : barre haute dessinée `y 0..57`, rect de scène `y 99.1` hauteur 0 ; 1168×730 : VIP dessiné `(317.1, 3.4, 181.4, 55.9)`, rect de scène `(317.1, 40.0, 181.4, 19.3)` | élevée (arithmétique) |

**Correction (G1, G2)** — `Rows::clicked` (`crates/reborn-app/src/scene_ui.rs`) :

- pointeur hors de toutes les lignes et événement autre que `Down` →
  `*captured = None`, retour `None` ;
- `Down` → capture seulement, retour `None` ;
- relâchement → `held = captured.take()`, activation si le point relâché et le
  point d'appui désignent la même ligne **et** `held == Some(selection)` ;
- `set_mouse_cursor` reste appelé sur un pointeur dans une ligne, mais sous
  `#[cfg(not(test))]` : le backend miniquad n'existe pas en test unitaire
  (`Backend has not initialized NATIVE_DISPLAY yet`).

**Non corrigé (G3, G4)** — hors périmètre d'écriture : G3 demande de choisir
la convention dans `reborn-render` (`Scene::click`) ou dans `Rows::hit` ; G4
demande de reprendre `ui_hud::scene_rect` (ou la source du focus). Voir §4.

---

## 2. Vérifications par résolution

Points testés : centre, quatre bordures, quatre points à 0,05 px hors boîte
(la projection `f32` ramène le bord exact à ~3e-5 px du canevas, mesuré à
1280×720 : `646.82306` → `474.00003` dans la référence).

| Fenêtre | `village_hit` (7 contrôles, tiroirs fermés) | `Rows::hit` (ligne 430×16) | Recouvrements d'actions (4 paires) |
|---|---|---|---|
| 938×522 | centre + 4 bords → action ; 4 hors → `None` | idem | Shop > Nursery > Achievements (Social) > Social |
| 1168×730 | idem | idem | idem |
| 1280×720 | idem | idem | idem |
| 1024×768 | idem | idem | idem |

Priorité décodée `5e05ac` vérifiée sur les quatre paires adjacentes qui se
recouvrent : `87` (Shop) au-dessus de `85` (Nursery), `85` au-dessus de `83`
(Collections), `99` (Social, remappé Succès par SOC01) au-dessus de `83` et de
`91` (Menu). Une seule action renvoyée dans chaque cas.

Langue longue : libellé allemand synthétique de 81 glyphes
(`Sonderangebot: Mammutschutzgebühr Übergangsrabatt für alle Bewohner der Eishöhle`,
largeur 8 px/glyphe, aucun cache ni police) : `fit_label` réduit l'échelle
sous 0,8 et le texte tient dans la largeur ; la boîte de ligne et le test de
clic ne changent pas aux quatre résolutions.

Glissement hors cible : appui dans la ligne, relâchement hors cible sans
`click` → aucune action, capture libérée ; `Up` rejoué avec le point d'appui →
toujours aucune action ; nouvel appui + relâchement dans la ligne → exactement
une action, capture consommée.

Redimensionnement pendant un appui : appui 938×522, relâchement en 1024×768 →
le point d'appui ne tombe plus sur la ligne, aucune action et capture libérée ;
la ligne reste cliquable à la nouvelle échelle.

Toucher : même chemin que la souris (`Gesture::read` → `PointerEvent` /
`click`), testé par les séquences `Down`/`Up` ci-dessus. Focus : décrit par
`Scene` (`Scene::click`, bornes semi-ouvertes) et comparé aux rectangles
projetés ; écart G3/G4 consigné.

---

## 3. Tests ajoutés (`scene_ui::tests`)

| Test | Contenu |
|---|---|
| `rows_hit_center_borders_and_outside_match_the_projected_box` | centre, 4 bordures (0,05 px dedans), 4 hors, quatre résolutions |
| `village_hit_center_borders_and_outside_match_the_drawn_boxes` | sept contrôles HUD, centre, 4 bordures, 4 hors, quatre résolutions |
| `overlapping_hud_actions_resolve_to_a_single_decoded_action` | quatre paires adjacentes en recouvrement, priorité décodée, une seule action |
| `overlapping_rows_and_a_replayed_release_fire_one_action` | fiche + bouton superposés : le dernier ajouté gagne ; relâchement rejoué → `None` |
| `dragging_off_a_row_cancels_the_capture_and_never_replays_it` | glissement hors cible, capture libérée, aucune action différée, une action au geste suivant |
| `resize_during_a_press_cancels_or_keeps_a_single_action` | redimensionnement pendant l'appui : annulation ou action unique |
| `long_language_labels_keep_the_list_geometry_and_hits` | libellé long synthétique : géométrie et cibles inchangées |

Tests existants réutilisés : `actions_win_over_the_card_beneath_them`,
`rows_select_the_visible_index_and_ignore_gaps_and_modals`,
`hud_action_keys_click_margins_and_keyboard_agree`,
`hud_actions_hidden_when_drawer_closed_and_priority_decoded`.

---

## 4. Branchements attendus (transmission à l'intégrateur)

Aucun branchement `main.rs` n'est nécessaire : `Rows::clicked` garde sa
signature (`&self, &mut Option<Selection>, PointerEvent, Option<[f32; 2]>, Panel, [f32; 2], [u32; 2]) -> Option<Selection>`)
et ses trois sites d'appel (`main.rs:5640`, `5909`, `6060`) restent valables.

Points à trancher hors périmètre :

- **G3** — choisir la convention de bord : soit `Scene::click`
  (`crates/reborn-render/src/scenes/mod.rs:214`, bornes semi-ouvertes) alignée
  sur la convention décodée inclusive, soit `Rows::hit` / `village_hit`
  alignés sur le rendu. Propriétaire : intégrateur + `reborn-render`.
- **G4** — `ui_hud::scene_rect` mappe `px` par `letterbox(window)` alors que le
  HUD est dessiné et cliqué en pixels directs (`750..`, `74409c`) : aux
  résolutions à bandes noires, le rectangle de focus (`controls.is_focused`)
  ne coïncide pas avec le bouton dessiné. Site d'appel :
  `ui_hud::draw_hud` (`state_of`, `controls.is_focused(layout.scene_rect(..))`)
  et `scene_ui::village_layout`. Propriétaire : HUD01/HUD10

---

## 5. Limites et points ouverts

- La convention de bord du client original est **décodée** (`6642c0`, élevée
  sur le code) mais non vérifiée à l'exécution ; G3 est documenté sans choix.
- `Controls::read` compare le point relâché et l'origine (`origin`) avant de
  rendre l'action ; ce chemin n'est pas exécutable en test unitaire (il lit
  `screen_width`/`mouse_position`). La règle est couverte au niveau des
  primitives (`village_hit`, `Rows::clicked`).
- Aucun essai client avec cache : tests synthétiques sans texture ni police ;
  aucun rendu réel du focus ni des lignes n'a été mesuré à l'écran.
- Le focus clavier (`F6`) n'est pas simulé au-delà de `Scene::click` /
  `is_focused` ; l'écart G4 n'est pas corrigé.

---

## 6. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` / `./dev agent conflicts --mine` | branche propre, `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app scene_ui::tests` | `20 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `277 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-app/src/scene_ui.rs` | formaté |
| `./dev agent check` | OK : 279 tests app, 90 core, 143 tests Python, clippy sans alerte sur ce fichier |
| `./dev build` | OK (binaire debug reconstruit) |
| `./dev smoke` | OK : mode 0, 120 images, `297.7 FPS`, `commit a13cf7be48342d4b847f83ca4d46a474eed0b733` |

---

## 7. Remise

- Branche `agent/ui-lot-geo03-geo04-geo08`, fichier
  `crates/reborn-app/src/scene_ui.rs` (capture `Rows::clicked` + 7 tests) et
  cette note.
- Prochaine vérification : trancher G3 (convention de bord) et G4 (focus HUD
  avec letterbox) avec l'intégrateur, puis rejouer le clic sur le bord droit
  d'un contrôle et l'anneau de focus à 1024×768.
