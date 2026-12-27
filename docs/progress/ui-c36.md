# C36 — Navigation, pile de fenêtres et saisie

Branche `agent/ui-c36`, base `f30df8cd789a6c2cac31f99da3fdc7a97e766981` (main
propre). Prérequis C22 (`bf70180`) vérifié ancêtre de `HEAD`. Aucune autre
tâche lancée. Aucune session Ghidra ni cache local ouvert.

## Périmètre livré

- `crates/reborn-app/src/ui_reborn.rs` : modèle pur de navigation
  (`Window`, `Detail`, `Back`, `Navigation`, `PointerEvent`,
  `PointerOutcome`, `ScreenMap`, `DRAG_THRESHOLD`) et 11 tests neufs.
- `docs/progress/ui-c36.md` : cette note.

Aucun autre fichier modifié. Néant hors périmètre.

## Décisions et provenance

| Sujet | Décision | Provenance | Confiance |
|---|---|---|---|
| Pile de fenêtres | Plusieurs niveaux empilés ; un retour ferme un niveau | `research/30` §3.1 (`FUN_004bcc38` : tableau de panneaux actifs, fermeture par identifiant) et §3.2 (`FUN_0049e844` : retour qui ferme une pile) | code élevée, association ID ↔ écran toujours non établie (`research/30` §9) |
| Écrans hors `Panel` | `Window::{Menu, Arcade, Quest, Popup}` dans la même pile que `Panel(_)` | gardes de `main.rs` : `completion` (popup), `quest_flow`, `arcade_open`, `panel_shown`, `started` (menu/chargement) | élevée (repérage du code courant) |
| Priorité modale | `Popup > Quest > Arcade > Panel > Menu > village` (`Window::rank`) | ordre exact des gardes de `main.rs` (l. 3560-3740, 4234, 4432) | élevée (code courant) |
| Fermeture par identifiant | `close(window)` retire l'entrée où qu'elle soit ; `open` ne crée pas de doublon et remonte la fenêtre au sommet ; `toggle` referme si c'est le sommet | `4bcc38` + `toggle_panel` de `main.rs` | élevée sur le mécanisme client, moyenne sur l'équivalence |
| Sous-niveaux | `Detail::{Sheet, Confirm}` : `Échap` les referme avant la fenêtre | ordre `main.rs` l. 3739-3760 (`shop_confirm`, `nursery_detail`, `shop_detail`) | élevée (code courant) |
| Capture du pointeur | L'appui capture la cible ; l'action n'est déclenchée qu'au relâchement dans la même cible, sans glissement ni changement de fenêtre | comportement attendu de la fiche (presser dedans / relâcher dehors) ; le client actuel activait dès l'appui (`is_mouse_button_pressed`) | élevée sur l'exigence, provenance originale non établie |
| Seuil de glissement | `DRAG_THRESHOLD = 10` px du canevas 938×522 | convention client (ordre de grandeur du « touch slop » Android), **aucune constante lue dans l'original** | basse |
| Multitouch | Un seul pointeur capturé à la fois ; les autres pointeurs sont ignorés (appui, déplacement, relâchement, annulation) | aucune observation originale ; décision de conception pour éviter les doubles activations | basse |
| Molette | Seule la fenêtre du sommet la consomme ; `None` = village (zoom) uniquement pile vide | `main.rs` : molette traitée par panneau (Shop/Nursery/Vip) et caméra du mode visionneuse gardée par `viewer_input` | élevée (code courant) |
| Focus | Focus par fenêtre supérieure, remis à zéro à chaque changement de pile ; `activate_focus` n'agit que sur le sommet | `Controls` de `scene_ui.rs` (`focused` remis à zéro dans `sync`) | élevée (code courant) |
| Transformation écran ↔ scène | `ScreenMap` unique : `scene` = `Viewport::hud(...).unproject`, `screen` = `project`, `hits` en bornes incluses ; letterbox rejeté | `Viewport::hud` de `reborn-render` ; bornes incluses `6642c0` (`scene_ui.rs`, `village_hit`) | élevée |

Aucune valeur de gameplay, aucun libellé `.LANG`, aucun actif : le module ne
contient que des règles d'entrée.

## Cas de recette

| # | Cas | Chemin d'accès | Action | Attendu | Observé | Verdict | Test |
|---|---|---|---|---|---|---|---|
| 1 | Deux niveaux puis deux retours | `Navigation` | `open(Help)` + `open(Options)` puis `back()` ×2 | Retour ferme Options, laisse Help modal et bloquant, puis rend le village ; un 3e retour est sans effet | Conforme | vérifié | `two_levels_require_two_backs_before_the_village` |
| 2 | Doublons de pile | `Navigation` | `toggle` du sommet, `open` d'un panneau déjà présent, `close` par identifiant | Aucun doublon ; `close` retire l'entrée où qu'elle soit | Conforme | vérifié | `closing_by_id_and_toggling_never_stack_duplicates` |
| 3 | Presser dedans, relâcher dehors | `Navigation::pointer` | `Down` dans la cible, `Up` hors cible, puis `Up` dans une autre cible | `Cancelled`, jamais `Activate` | Conforme | vérifié | `press_inside_release_outside_cancels_without_action` |
| 4 | Annuler un geste | `Navigation::pointer` | Glissement au-delà du seuil puis `Up` dans la cible ; `Cancel` système ; changement de fenêtre pendant l'appui | `Cancelled` / `Consumed`, aucune activation | Conforme | vérifié | `gesture_cancels_on_drag_pointer_cancel_and_window_change` |
| 5 | Molette | `Navigation::wheel` | Molette pile vide, avec 1 puis 2 fenêtres, puis retours | `None` (village) seulement pile vide ; `Some(sommet)` sinon ; le village reste bloqué | Conforme | vérifié | `wheel_only_reaches_the_top_window` |
| 6 | Glisser (micro-tolérance) | `Navigation::pointer` | `Move` sous le seuil puis `Up` dans la cible | `Activate` conservé sous `DRAG_THRESHOLD` | Conforme | vérifié | `gesture_cancels_on_drag_pointer_cancel_and_window_change` |
| 7 | Multitouch | `Navigation::pointer` | 2e pointeur `Down`/`Move`/`Up`/`Cancel` pendant la capture du 1er | 2e pointeur `Ignored`, 1er pointeur active une seule fois | Conforme | vérifié | `multitouch_second_pointer_is_ignored` |
| 8 | Échap (cascade) | `Navigation::back` | `Shop` + `Sheet` + `Confirm` puis Échap ×4 ; appui en cours annulé | `Detail(Confirm)` → `Detail(Sheet)` → `Window(Shop)` → `Village` ; appui annulé sans activation du niveau inférieur | Conforme | vérifié | `escape_unwinds_details_then_windows` |
| 9 | Aucune action village derrière une fenêtre | `Navigation::world_click`, `pointer` | Ouvrir chaque type de fenêtre (`Menu`, `Panel`, `Arcade`, `Quest`, `Popup`) puis clic/appui village | `WorldClick::Nothing`, appui `Consumed` (jamais `World`), molette captée ; état nominal du village : `Collect(4)` et `Down` → `World` | Conforme | vérifié | `no_world_action_behind_any_window` |
| 10 | Priorité modale | `Window::rank`, `Navigation::priority` | Comparer les rangs, empiler `Help` puis `Arcade`, revenir | `Popup > Quest > Arcade > Panel > Menu` ; priorité du sommet, retour à celle de Help | Conforme | vérifié | `modal_priority_order_matches_main_guards` |
| 11 | Focus | `Navigation::{cycle_focus, set_focus, activate_focus}` | Cyclage, ouverture d'un niveau, retour | Pas de focus sans fenêtre ; le focus ne traverse pas une modale et n'est pas restauré implicitement | Conforme | vérifié | `focus_never_crosses_a_modal` |
| 12 | Transformations écran ↔ scène | `ScreenMap` | 938×522, 1280×720, 1920×1080, 3440×1440 ; coin, centre, hors cible, letterbox | Identité en 938×522 ; aller-retour exact ; centre dans la cible ; letterbox sans clic | Conforme | vérifié | `screen_map_round_trips_both_references_and_large_format` |
| 13 | Parcours réel dans le client | `main.rs` | Ouvrir Aide → Options → Échap ×2, clic maintenu/relâché, molette, multitouch, Échap | Le client doit utiliser `Navigation` à la place de `panel: Option<Panel>` | Non branché : `main.rs` hors périmètre | bloqué (à intégrer) | — |

Cas sans objet : état vide/erreur/indisponible d'un panneau (rendu, hors
navigation) ; paiement, réseau et sauvegarde (hors saisie).

## Branchement à intégrer dans `main.rs`

Le parcours réel n'est **pas** modifié : `main.rs` est interdit d'écriture.

1. **Symbole** : `ui_reborn::Navigation` (aussi `ui_reborn::Window`,
   `ui_reborn::Detail`, `ui_reborn::Back`, `ui_reborn::PointerEvent`,
   `ui_reborn::PointerOutcome`, `ui_reborn::ScreenMap`).
2. **Appelant** : boucle de rendu de `crates/reborn-app/src/main.rs`, bloc
   `mode == 2` (l. 3474-5700) : remplacer la variable `panel: Option<Panel>` et
   les variables `arcade_open`, `quest_flow`, `completion`, `selected`/focus
   par un `nav: ui_reborn::Navigation` unique.
3. **Signature des opérations** :
   - `nav.open(Window::Panel(p)) -> bool`, `nav.toggle(Window::Panel(p)) -> bool`,
     `nav.close(Window::Panel(p)) -> bool` (remplace `toggle_panel`/`close_panel`).
   - `nav.back() -> Back` (remplace la cascade Échap l. 3739-3780 et les
     fermetures de `completion.pop_front()`).
   - `nav.open_detail(Detail::Sheet | Detail::Confirm) -> bool` (remplace
     `nursery_detail`, `shop_detail`, `shop_confirm.pending`).
   - `nav.world_receives() -> bool` (remplace `world_input` l. 3562-3563 et
     `viewer_input` l. 3405-3406).
   - `nav.wheel() -> Option<Window>` (remplace les trois `if panel == Some(...)`
     molette l. 3662-3695 et le zoom caméra l. 3446).
   - `nav.pointer(PointerEvent, hit) -> PointerOutcome` : `hit = |p| rows.hit(p,
     ...)` (`scene_ui::Rows::hit`, déjà en coordonnées de scène).
   - `ScreenMap::new([w, h])` remplace `hud_viewport`/`hud_rect` (l. 292-309)
     et `scene_ui::pointer` (`Viewport::hud` + `point.into()`).
   - `nav.world_click(hit, ready)` remplace le calcul `world_click(...)` gardé
     par `world_input` (l. 4555-4590).
4. **Entrées/sorties** : entrées = événements `PointerEvent` déjà convertis en
   coordonnées de scène + prédicat de test de collision de la fenêtre
   supérieure ; sorties = `PointerOutcome`, `Back`, `Option<Window>`,
   `WorldClick`. Aucune de ces fonctions ne touche au rendu ni à la
   simulation ; le son (`sfx_ui_open`, `sfx_ui_close`, `sfx_ui_back`,
   `sfx_ui_denied`) reste joué par l'appelant selon `Back`/`PointerOutcome`.
5. **Gestion d'erreur** : `open`/`toggle`/`close` rendent `bool` (pile
   réellement modifiée) ; `back()` sur pile vide rend `Back::Village`
   (l'appelant peut ouvrir `Help`, comportement actuel l. 3765) ; `ScreenMap::new`
   rend `None` pour une fenêtre nulle (protégée par `max(1)` comme
   `hud_viewport`) ; un pointeur non capturé ou hors fenêtre ne déclenche
   jamais d'action (`Ignored`/`Consumed`/`Cancelled`).
6. **Test de bout en bout attendu** (dans `main.rs` ou un module de test dédié
   après branchement, hors périmètre C36) : monter `Navigation`, ouvrir
   `Panel::Help` puis `Panel::Options`, injecter `PointerEvent::Down` dans une
   ligne de la fenêtre supérieure puis `Up` hors ligne (aucune sélection),
   injecter `Wheel` (n'affecte pas le zoom caméra), injecter deux pointeurs
   (aucune double activation), injecter `Back` ×2 (retour exact à
   `Back::Village`) et vérifier que `world_click` sur un objet prêt rend
   `WorldClick::Nothing` tant que la pile n'est pas vide.

Remarque d'intégration : `Panel::Status` mappe actuellement `Screen::VillageStatus`
comme `Screen::Achievements`; la pile n'y change rien.

## Commandes réellement lancées

- `git status --short`, `./dev agent conflicts --mine` : propre, 0 chemin partagé.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests`
  : 14 réussis (dont 11 neufs C36), 0 échec.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : 128 réussis,
  0 échec.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_reborn.rs` (après correction de
  `unnecessary_lazy_evaluations`).
- `rustfmt --edition 2021 crates/reborn-app/src/ui_reborn.rs` (fichier touché
  uniquement).
- `./dev build` : succès (2 avertissements `dead_code` préexistants,
  `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, 1280×720, `xvfb-run` absent mais
  `DISPLAY=:0` disponible ; sortie `render: 120 frames … 947.1 FPS`.
- `./dev agent check` : vert (garde, liens, rustfmt infra, build, tests
  workspace, Clippy, 143 tests Python).

Échecs rencontrés : `Panel::Quest` inexistant (corrigé en `Panel::Quests`) ;
deux attentes de test erronées (fermeture successive de `Shop`, pointeur après
`Échap` sur pile vide) corrigées pour décrire le comportement attendu.

## Limites et réserves

- Le parcours réel du client reste l'ancien (`panel: Option<Panel>`, activation
  à l'appui, pas de pile) : **à intégrer** par l'orchestrateur, `main.rs` hors
  périmètre.
- `DRAG_THRESHOLD`, la règle multitouch et la priorité exacte entre écrans hors
  `Panel` et panneaux n'ont pas de source originale : conventions client
  documentées, confiance basse à moyenne.
- `research/30` §9.2 rappelle que la correspondance ID de panneau ↔ écran de la
  pile retour originale (`6`, `0x6d`, `7`, `0x2f`, `0x67`, `0x55`, `0x56`) n'est
  pas établie ; la pile implémentée est donc une pile générique, pas encore
  appariée aux identifiants Ghidra.
- Aucune vérification visuelle par capture ni test tactile sur appareil : les
  cas sont couverts par tests déterministes (horloge/entrées injectées), pas par
  comparaison à une référence.

## Prochaine vérification

1. Intégrer le branchement `main.rs` (lot d'intégration) puis rejouer le
   parcours réel : Aide → Options → Échap ×2, appui maintenu/relâché, molette,
   glisser, multitouch (deux doigts sous Android), Échap sur chaque panneau.
2. Confirmer à l'écran, sur 1280×720 et 938×522 puis un format large, qu'aucun
   clic ni zoom caméra ne passe derrière une modale.
3. Rattacher la pile aux identifiants de panneaux de `research/30` §3.2 lorsque
   la correspondance ID ↔ écran sera décodée.
