# C39 — Pause et reprise

Branche `agent/ui-c39`, base `7470f415b75519e25caaff3442fa25e189322b97`
(main propre). Prérequis C30 (contrôle P=12) et C37 (typographie/clips/
textures) présents sur la base et relus (`research/70-p12-controle.md`,
`docs/progress/ui-c37.md`). Aucun cache local ni profil utilisateur modifié,
aucune autre tâche lancée, aucun fichier hors périmètre touché.

## Périmètre livré

- `crates/reborn-app/src/ui_menu.rs` :
  - `MenuOutcome` (`Close`, `Back`, `OpenSubpage`, `Unavailable`,
    `ExitClient`) et `outcome(fiche)` : issue pure d'une fiche P=12 ; le son
    décodé suit l'issue (`MenuOutcome::sound`).
  - `ExitRequest` : demande de sortie explicite du client, séparée de la
    fermeture du menu et du retour ; aucune fiche de P=12 ne la produit.
  - `back_target(panel)` et `back(panel, fade, audio)` : retour d'une
    sous-page (`Options`/`Guide`) vers P=12 (`sfx_ui_back`), sans nouvelle
    ouverture ni fermeture du menu.
  - `transition_locked(fade)` et `input_ready(fx)` : verrou pendant le fondu
    (`Transition::PANEL`, 220 ms). `activate` ignore une activation pendant la
    transition ; `draw` n'ajoute plus de zone tactile ni d'état survol/appui
    tant que `fx.alpha < 1.0`.
  - `world_receives_input(panel)` : l'entrée ne revient au village que si
    aucun panneau n'est ouvert.
  - `MenuState::focus_lost()` et `selected_action()` exigeant
    `keyboard_focus` ; `select_next`/`select_prev` repartent du premier
    (ou dernier) bouton visible sans focus clavier résiduel.
  - 5 tests neufs dans `ui_menu::tests`.
- `crates/reborn-app/src/menu.rs` :
  - `wrap_guide_body` réutilise `ui_reborn::wrap_label` (C37) pour le corps
    de l'aide, avec les mêmes marges/échelle que `scene_ui::draw_page`
    (`GUIDE_TEXT_SCALE = 0.62`, marges 48/44, convention client existante).
  - 1 test neuf dans `menu::tests`.
- `docs/progress/ui-c39.md` : cette note.

Aucun branchement dans `main.rs` n'a été fait (fichier laissé au
coordinateur) : voir « À intégrer » ci-dessous.

## Décisions, provenance et confiance

| Sujet | Décision / correctif | Provenance | Confiance |
|---|---|---|---|
| Fermeture (fiche 0) | `*panel = None`, `fade.set(false)`, `sfx_ui_close` | `research/66 §8/§9` (`49ea08`, `4bcc38`, `5e0850` cas 0x0c) | élevée |
| Retour sous-page | `Options`/`Guide` → `Panel::Help`, `sfx_ui_back`, pas de nouvelle ouverture | `docs/validation/08-menu-aide.md` (son de fermeture/retour) ; pile `FUN_0049e844` (research/30 §3.1) | moyenne sur le son exact ; élevée sur la distinction de pile |
| Sortie du client | Jamais produite par une fiche P=12 ; `ExitRequest` séparée, à consommer par l'hôte | C23 §8 (aucun callback de sortie dans les fiches 0…13) ; `research/67 §6` (Quitter hors P=12) | élevée sur l'absence dans P=12 ; sortie non câblée |
| Transition | Blocage des activations et zones tactiles tant que `fx.alpha < 1.0` / fondu actif | `research/66 §2/§9` (fondu `UI+8f4 = 2`, durée non résolue) ; `Transition::PANEL` (D2, 220 ms, basse) | élevée sur l'existence du fondu ; basse sur 220 ms |
| Focus perdu | Efface sélection + focus clavier ; `selected_action` exige le focus | exigence fiche ; aucune observation originale du focus | moyenne (règle client) |
| Clic parasite village | Entrée village seulement si `panel.is_none()` ; `activate` d'une cible indisponible ou sans callback laisse le panneau ouvert | gardes de `main.rs` (`world_input`, `viewer_input`, `Rows`) ; comportement requis par la fiche | élevée (modèle testé) |
| Retour à la ligne de l'aide | `ui_reborn::wrap_label` (C37) ; échelle 0,62 et marges 48/44 reprises de `scene_ui::draw_page` | C37 (`ui_reborn.rs`) ; `scene_ui::draw_page` | élevée (code) ; rendu non vu |
| Libellés | Aucun texte de jeu ni libellé codé en dur ajouté ; seuls les sons décodés (`sfx_*`) et clés existants | `research/66 §8/§9` | élevée |

## Tableau des cas de recette

| # | Cas | Chemin d'accès / test | État initial | Action | Attendu | Observé | Verdict |
|---|---|---|---|---|---|---|---|
| 1 | Deux cycles ouverture → sous-page → retour → fermeture | `ui_menu::tests::two_cycles_open_subpage_back_close_reset_cleanly` | panneau fermé, `fade` prêt | cycle 1 : Settings (fiche 2) → Options → retour → fiche 0 ; cycle 2 : Help (fiche 4) → Guide → retour → fiche 0 | panneau `Help` après retour, son de retour ; `None` + `fade.open = false` après fermeture ; entrée village rendue seulement après fermeture | conforme | vérifié (modèle) ; parcours réel **à intégrer** |
| 2 | Distinction fermeture / retour / sortie client | `ui_menu::tests::close_back_and_exit_client_are_distinct_outcomes` | panneau P=12 ouvert | lecture des issues de toutes les fiches 0…37, retour sur P=12, demande de sortie | fiche 0 = `Close` (`sfx_ui_close`), aucun fiche = `ExitClient` ; retour depuis `Help` refusé ; `ExitRequest` demande puis se consomme une fois | conforme | vérifié (modèle) ; sortie client **à intégrer** |
| 3 | Focus perdu | `ui_menu::tests::lost_focus_blocks_keyboard_activation_until_new_navigation` | sélection clavier sur la fiche 0 | `focus_lost()` puis sélection résiduelle sans focus, puis nouvelle navigation | aucune activation clavier tant que le focus n'est pas rétabli ; la navigation reprend au premier bouton | conforme | vérifié (modèle) ; événement de perte de focus de fenêtre non branché |
| 4 | Clic rapide pendant la transition | `ui_menu::tests::rapid_click_during_transition_is_ignored` | `fade.open = true`, `elapsed_ms = 0` ; puis sous-page en cours de fondu | `activate(0)`, `activate(2)`, `back` pendant le fondu ; puis après 220 ms | activations et retour ignorés pendant le fondu ; `input_ready` faux sous alpha 1 ; retour accepté une fois la transition finie | conforme | vérifié (modèle) ; rendu non vu |
| 5 | Aucun clic parasite au village | `ui_menu::tests::village_never_receives_input_while_pause_layer_is_open` | panneau ouvert (Help/Options/Guide) ou autre panneau | clic sur cibles indisponibles (3, 5, 6, 7, 10, 11, 12, 13) ou sans callback (1, 8, 9, 14) | panneau inchangé, entrée village toujours bloquée ; village accessible seulement sans panneau | conforme | vérifié (modèle) |
| 6 | Sous-pages : Options et Guide | `menu::tests::guide_wrapping_uses_c37_rule_and_handles_empty_and_long_words` | corps vide, court, avec saut de ligne, mot plus long que la ligne | retour à la ligne C37 | corps vide → aucune ligne ; lignes ≤ largeur ; saut explicite conservé ; mot long laissé seul | conforme | vérifié (modèle) ; contenu réel `.LANG` et rendu **non vérifiés** |
| 7 | Cibles sans écran Reborn (contact, crédits, consentement, DLC, pages web) | `ui_menu::tests::village_never_receives_input_while_pause_layer_is_open` et tests existants `callbacks_targets_and_sounds_match_dossier` | panneau P=12 ouvert | activation de chaque fiche | journal + son décodé (`sfx_ui_denied` pour les pages web), panneau inchangé | conforme | vérifié (modèle) ; aucun écran dédié (hors périmètre C39) |
| 8 | Recette visuelle 1:1 (géométrie, contraste, 1280×720, 938×522, large, tactile) | — | — | — | comparaison aux captures de référence | aucune capture originale appariée dans ce worktree ; aucun cache d'assets chargé dans les tests | **non vérifié** |

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD` : propre, `HEAD =
  7470f415b75519e25caaff3442fa25e189322b97` ; `./dev agent conflicts --mine` :
  0 chemin partagé.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_menu.rs
  crates/reborn-app/src/menu.rs` (seuls fichiers Rust touchés).
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : **151 réussis,
  0 échec** (dont 6 tests neufs C39). Premier essai : 2 échecs de tests
  attendus corrigés (verrou de transition non simulé dans l'ancien test
  `activate_closes_or_routes_existing_panels`, reprise de navigation après
  focus perdu).
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_menu.rs` ni `menu.rs` après annotation
  `allow(dead_code)` des symboles à brancher (avertissements restants
  préexistants : `ui_tutorial.rs`, `main.rs`, autres crates).
- `./dev build` : succès (avertissements `dead_code` préexistants,
  `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, 1280×720, sortie 0
  (`render: 120 frames 1304.2 FPS`), sans cache utilisateur (police UI non
  chargée, audio muet). Le smoke ne valide pas le parcours pause ni le rendu
  réel.
- `./dev agent check` : voir résultat de la remise ci-dessous.

## Échecs rencontrés

- Le premier jet bloquait les activations pendant le fondu, ce qui cassait
  l'ancien test `activate_closes_or_routes_existing_panels` qui réutilisait un
  `Fade` encore en cours d'ouverture ; le test simule désormais des
  transitions terminées (`elapsed_ms = Transition::PANEL.duration_ms`).
- Après `focus_lost`, une sélection résiduelle empêchait `select_next` de
  repartir du premier bouton ; corrigé dans `select_next`/`select_prev`
  (position courante ignorée sans `keyboard_focus`).

## Limites et réserves

- **Non branché dans `main.rs`** : `back` (Échap/bouton retour depuis
  Options/Guide ouvre encore `Help` via `toggle_panel`, son `sfx_ui_open` et
  nouveau fondu au lieu de `sfx_ui_back`), `focus_lost` (perte de focus de
  fenêtre non suivie), `ExitRequest` (aucune sortie explicite du client n'est
  déclenchée aujourd'hui ; aucune fiche P=12 ne doit la déclencher).
- **Rendu non visualisé** : aucun cache d'assets dans ce worktree et aucune
  capture de référence appariée ; la géométrie/le texte/le contraste à
  1280×720, 938×522 et en format large restent non vérifiés. Le smoke
  synthétique ne suffit pas à déclarer la concordance 1:1.
- `Transition::PANEL` (220 ms, glissement 40 px) reste une valeur D2 de
  confiance basse ; la durée du fondu original (`DAT_165ba00`) n'est pas
  résolue (C23 §12.4).
- Le menu P=12 conserve la disposition de repli client de C24/C30 (`UI+1190[12]`
  non extrait) ; C39 ne modifie pas la géométrie.
- Les cibles sans écran (contact, crédits, consentement, DLC, pages web)
  restent des journaux + sons décodés ; aucune page web ni contenu propriétaire
  n'est reconstitué.

## À intégrer dans `main.rs` (lot coordinateur)

1. **Retour depuis les sous-pages**
   - Symbole : `ui_menu::back`.
   - Appelant : branche `if pressed(KeyCode::Escape)` de `main.rs` (~l. 3762),
     remplacer
     `toggle_panel(&mut panel, &mut panel_fade, &mut audio, Panel::Help)` par
     `if !ui_menu::back(&mut panel, &mut panel_fade, &mut audio) { /* repli */ }`
     pour `Panel::Guide | Panel::Options`. Le même chemin couvre le bouton
     retour/fermeture de `scene_ui` (action `Back` mappée sur `Escape`).
   - Signature : `pub(super) fn back(panel: &mut Option<Panel>, fade: &mut Fade,
     audio: &mut Option<AudioEngine>) -> bool`.
   - Entrées/sorties : panneau courant, fondu, audio ; rend `true` si
     `Options`/`Guide` est remplacé par `Help` avec `sfx_ui_back`, `false`
     sinon (autre panneau, panneau fermé ou transition en cours).
   - Erreur : aucune (fonction totale, pas d'`unwrap`).
   - Test de bout en bout attendu : ouvrir H, activer Options (fiche 2),
     appuyer sur Échap → retour à `Panel::Help` avec `sfx_ui_back`, sans
     nouvelle ouverture ni clic village ; référence modèle :
     `two_cycles_open_subpage_back_close_reset_cleanly`.
2. **Focus perdu**
   - Symbole : `MenuState::focus_lost`.
   - Appelant : gestion des événements de fenêtre (`WindowEvent::Focused(false)`
     ou perte de focus Macroquad) et, au choix, clic souris qui retire le focus
     clavier (remplace `menu_state.keyboard_focus = false`).
   - Signature : `pub(super) fn focus_lost(&mut self)`.
   - Entrées/sorties : efface `selected` et `keyboard_focus` ; `selected_action`
     renvoie `None` tant qu'aucune navigation clavier n'a repris.
   - Test de bout en bout attendu : flèches pour sélectionner, perte de focus,
     Entrée → aucune activation ; test modèle :
     `lost_focus_blocks_keyboard_activation_until_new_navigation`.
3. **Sortie explicite du client**
   - Symbole : `ExitRequest::request()` / `take()` et `MenuOutcome::ExitClient`.
   - Appelant : aucun dans P=12 (aucune fiche décodée). Si une action de
     sortie explicite est ajoutée par C57/C58 ou une fiche de l'hôte, appeler
     `exit.request()`, puis si `exit.take()` fermer la fenêtre
     (`macroquad::miniquad::window::quit()` ou équivalent). Ne jamais mapper
     la fiche 0 (`MenuOutcome::Close`) ni `back` sur la sortie du client.
   - Entrées/sorties : état booléen consommé une seule fois.
   - Test de bout en bout attendu : fiche 0 ferme seulement le menu (village
     visible, application toujours ouverte) ; demande explicite → fermeture.
     Modèle : `close_back_and_exit_client_are_distinct_outcomes`.

## Prochaine vérification

1. Intégrer les points 1–3 dans `main.rs` puis rejouer les deux cycles au
   clavier et à la souris/tactile.
2. Charger le cache local en lecture seule et comparer les captures P=12,
   Options et Guide à 1280×720, 938×522 et en format large ; sans capture
   appariée, consigner « non vérifié ».
3. Mesurer la durée réelle du fondu original si une capture vidéo est
   disponible (remplace la valeur provisoire 220 ms).
