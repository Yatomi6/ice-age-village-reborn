# C38 — HUD du village et raccourcis

Branche `agent/ui-c38`, base `c8ace48053e7d35c7b61c42adc83b02df8a0a7df`
(main propre, C37 intégrée). Prérequis présents sur la base et relus :
C28 (`ui_hud.rs` HUD 1:1 P=0, `village_hit`, `HudState`),
C29 (`research/69-hud-mesures-captures.md`),
C35 (`docs/validation`, `tools/ui_capture_matrix.py`),
C37 (`ui_reborn::fit_label`, `MIN_LABEL_SCALE`, `ClipStack`, etc.),
C36 (`Navigation`, `ScreenMap`, `Controls` dans `scene_ui.rs`).
Aucun cache local ni profil utilisateur modifié, aucun autre fichier touché.

## Périmètre livré

- `crates/reborn-app/src/ui_hud.rs` :
  - `logical_height_for` + champ `HudLayout::logical_height` : exceptions de
    résolution décodées (`research/68 §1`, élevée : 768 pour 1024×768 et
    2048×1536, 720 pour 1024×720 et 1280×960, 640 ailleurs). `scale`,
    `logical_width`, bornage des hitboxes, tiroir gauche et `logical_view` du
    rendu utilisent cette hauteur. La règle générale hors résolutions citées
    reste non décodée (confiance M).
  - `hud_text_layout` + `draw_hud_text` : réutilise `ui_reborn::fit_label` et
    `MIN_LABEL_SCALE` (C37). Un compteur ou un libellé long s'arrête au
    plancher 0,55 puis est tronqué par `...` au lieu de rétrécir sans borne ;
    texte vide non dessiné.
  - `xp_geometry` et pied hérité : une fraction NaN vaut 0, ±∞ restent bornés
    à [0,1].
  - `HudState::{toggle_goals, toggle_tools, close_drawers}` : bascule unique
    des tiroirs (un appel = un changement d'état) et fermeture des deux
    tiroirs au changement de monde sans toucher à `a00`. Non branchés dans
    `main.rs` (voir « À intégrer »).
  - `HudLayout::controls` : ordre de priorité aligné sur le dessin décodé
    (barre haute, avatar, GOALS/STUFF, puis actions dans l'ordre décodé
    2, 1, 0, 4, 3 ; le dernier est au-dessus), conforme à
    `scene_ui::village_controls`.
  - 6 tests neufs (16 tests `ui_hud` au total) couvrant les cas obligatoires.
- `docs/progress/ui-c38.md` : cette note.

## Décisions, provenance et confiance

| Sujet | Décision / correctif | Provenance | Confiance |
|---|---|---|---|
| Hauteur logique | exceptions 1024×768, 2048×1536 → 768 ; 1024×720, 1280×960 → 720 ; sinon 640 | `research/68 §1` (`743f98`, `74409c`) | élevée sur les cas cités ; M sur la généralisation |
| Compteurs/libellés longs | plancher `MIN_LABEL_SCALE = 0.55` puis troncature `...` via `fit_label` | C37 (`ui_reborn.rs`, convention client) ; aucune constante lue dans l'original pour le plancher | élevée (comportement testé) ; **basse** sur la valeur 0,55 |
| Fraction XP non finie | NaN → 0 ; ±∞ bornés | code client (`research/63`, `59abd4`) | élevée (défense, pas de source original) |
| Priorité des actions | 83 < 85 < 87 < 91 < 99 (indices 2, 1, 0, 4, 3) | `research/68 §8` (`5e05ac`, visite inverse) | élevée sur le code ; rendu non vu |
| Tiroirs et monde | `toggle_*`/`close_drawers` purs, état fourni par `HudState` | `research/68 §7` (`UI+a27`/`UI+a28`, M) ; changement de monde C51 | M |
| Deux environnements (neige/jungle) | `draw_hud` ne reçoit aucune donnée de biome : la géométrie et les clés sont identiques sur les deux captures #1/#21 | `research/69 §1` et `docs/design/inventaire-captures.md` §21 | M (structure) ; rendu **non vérifié** |
| Zoom ±, plein écran, pied XP | conservés tels quels (héritage hors P=0), non modifiés | `research/68 §9`, `research/69 §4` | écart connu, non résolu (hors fiches P=0) |

## Tableau des cas de recette

| # | Cas | Chemin d'accès / test | État initial | Action | Attendu | Observé | Verdict |
|---|---|---|---|---|---|---|---|
| 1 | HUD nominal (barre haute, nom, niveau, XP, pièces/glands, `+`, menu, avatar, GOALS/STUFF, badge) | tests C28 conservés (`hud_logical_reference_cases_match_c27`, `hud_boxes_fit_both_reference_windows`, `hud_hitboxes_*`, `hud_fades_*`, `hud_xp_*`, `hud_name_*`) | `HudState::default()` | aucune | boîtes/échelle/fondus conformes aux fiches P=0 | tests verts | vérifié (modèle) ; rendu **non vérifié** |
| 2 | Tiroir gauche GOALS ouvert | `hud_controls_exclude_closed_drawer_actions` ; `draw_hud` branche `state.goals_open` | `goals_open = true` | ouverture | aucun contrôle cliquable décodé en plus ; panneau dessiné | `controls` identique au tiroir fermé | vérifié (modèle) ; visuel **non vérifié** |
| 3 | Tiroir droit STUFF ouvert, 5 actions | `hud_reaches_every_destination_once_and_maps_back_by_shortcut` | `tools_open = true` (938×522 et 1280×720) | clic centre de chaque action | Shop, Nursery, Collections, Achievements (Social), Help (Menu) ; un seul `Action` par clic ; fermé → aucune destination du tiroir | conforme | vérifié (modèle) ; parcours souris réel **non testé** |
| 4 | Compteurs nuls | `hud_counters_cover_zero_long_and_simultaneous_gain`, `hud_long_counters_and_labels_stop_at_minimum_scale_then_truncate` | pièces/glands = 0 | lecture | `"0"` dans la largeur disponible, échelle préférée 0,66 | conforme | vérifié (modèle) |
| 5 | Compteurs longs | mêmes tests | `u64::MAX` = `18,446,744,073,709,551,615` | lecture | plancher 0,55 puis `...`, largeur ≤ boîte | conforme | vérifié (modèle) ; police réelle non mesurée |
| 6 | Gain simultané | `hud_counters_cover_zero_long_and_simultaneous_gain` | pièces 12 345, glands 9 876 543, XP 100 % niveau 5 | relecture du même instant | compteurs et jauge relus indépendamment, sans accumulation ; niveau 2 à 0 % masqué | conforme | vérifié (modèle) ; boucle de rendu **non testée** |
| 7 | Touches aux bords | `hud_edge_touches_are_inclusive_and_clamped_to_logical_area` | tiroir fermé, 938×522 et 1280×720 | clic sur les 4 coins de chaque hitbox, puis ε hors cible | bornes incluses (`>=`/`<=`), ε hors cible ne déclenche rien, bornage à la zone logique et à la largeur/hauteur logiques | conforme | vérifié (modèle) |
| 8 | Basculer de monde avec tiroir ouvert | `hud_world_switch_closes_both_drawers_and_keeps_fade` ; `HudState::close_drawers` | `goals_open` et `tools_open` vrais, `a00 = −250` | `close_drawers()` | deux tiroirs fermés, `a00` conservé, actions non cliquables | conforme (helper) | **à intégrer** : le client n'a pas de changement de monde dans `main.rs` (C51) ; aucun appel réel |
| 9 | Chaque destination et le retour, sans doubler une action | `hud_reaches_every_destination_once_and_maps_back_by_shortcut` | tiroir fermé/ouvert | clic centre, puis lecture des touches | destinations distinctes, touche unique par destination (`panel_target`), GOALS/STUFF touches distinctes, double bascule = état initial, `Back` = Échap sans doublon | conforme (modèle) | vérifié (modèle) ; retour par `Controls::read` (entrées Macroquad) **non exécuté ici** |
| 10 | Formats : 938×522, 1280×720, format large 3440×1440, exceptions 1024×768/2048×1536/1024×720/1280×960 | `hud_boxes_fit_both_reference_windows`, `hud_logical_height_uses_decoded_resolution_exceptions` | — | calcul de boîtes | toutes les boîtes P=0 restent dans la fenêtre, échelle et largeur logiques conformes | conforme | vérifié (modèle) ; aucune capture à ces tailles comparée |
| 11 | Deux environnements (neige #1, jungle #21) | lecture `draw_hud` ; aucun paramètre de biome | — | — | même HUD sur les deux biomes | aucune différence de code possible | **non vérifié** visuellement (pas de capture comparable produite) |
| 12 | Captures #1, #3, #5, #21 / panneau C21 P=0 | `python3 tools/ui_capture_matrix.py --list-captures` (fiche) ; mesures `research/69` | — | comparaison pixel | référence disponible | aucune capture rejouée dans ce lot ; mesures C29 citées | **non vérifié** (comparaison pixel hors de ce lot) |

Exclusions justifiées :
- Zoom ±, plein écran et pied XP : absents des fiches `P=0` (`research/68 §9`,
  `research/69 §4`), conservés en héritage ; ce lot ne les retire pas.
- Variante popup (`#2`/`#26`) : hors `P=0`, aucun état associé dans `draw_hud`.
- Sprites non rapprochés (`903`, `501`, `500`, `200`, `201`, `202`) : skin
  client conservé, documenté C28.
- Souris/tactile réel et double activation matérielle : aucun appareil ni
  référence ; seul le modèle (`village_hit`, `controls`, `key`) est testé.

## À intégrer (lot d'intégration, `main.rs` hors périmètre)

1. **Bascule des tiroirs sans duplication**
   - Symbole : `ui_hud::HudState::toggle_goals(&mut self) -> bool`,
     `ui_hud::HudState::toggle_tools(&mut self) -> bool`.
   - Appelant : `main.rs`, bloc `match id.as_str()` (`"hud_goals"` /
     `"hud_tools"`, lignes ~3588–3608).
   - Entrées/sorties : état mutable du HUD ; renvoie le nouvel état
     (`true` = ouvert). Effet unique : un appel = une bascule. Erreur : aucune
     (état booléen local).
   - Remplacement suggéré : `let open = hud_state.toggle_goals();` puis son
     `sfx_ui_expand`/`sfx_ui_retract` selon `open`.
   - Test de bout en bout : clic STUFF ouvre la colonne, clic STUFF ferme ;
     `F9`/`F10` basculent une seule fois par appui.
2. **Changement de monde avec tiroir ouvert (C51)**
   - Symbole : `ui_hud::HudState::close_drawers(&mut self)`.
   - Appelant : `main.rs`, au point où le monde/biome ou l'extension change
     (à créer par C51 ; aucun changement de monde n'existe encore dans le
     client).
   - Entrées/sorties : met `goals_open` et `tools_open` à `false`, conserve
     `a00`. Erreur : aucune.
   - Test de bout en bout : ouvrir STUFF puis GOALS, changer de monde,
     revenir au village : les deux tiroirs sont fermés et les actions de la
     colonne ne répondent pas tant que STUFF n'est pas réouvert.

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD`, `./dev agent conflicts --mine` :
  branche `agent/ui-c38`, base `c8ace48053e7d35c7b61c42adc83b02df8a0a7df`,
  0 chemin partagé.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_hud.rs` (seul fichier Rust
  touché).
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests` :
  16 réussis, 0 échec (dont 6 neufs).
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : 145 réussis,
  0 échec.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_hud.rs` (les avertissements restants sont
  préexistants dans `main.rs`, `ui_tutorial.rs`, `reborn-render`).
- `./dev build` : succès (3 avertissements `dead_code` préexistants dans
  `ui_tutorial.rs`).
- `DISPLAY=:0 ./dev smoke` : 120 images, mode 0, 1280×720,
  `1510.9 FPS`, sortie 0. Le smoke ne valide pas le HUD dans le cache absent
  (`ui font 1_000 not loaded from cache textures`).
- `./dev agent check` : voir résultat de la remise ci-dessous.

## Échecs rencontrés

- Deux attentes de test initialement fausses (mauvaise hauteur de bornage
  synthétique ; bascule GOALS inversée) corrigées dans le test.
- Découverte : au centre de la 5ᵉ action (Menu) tiroir fermé, le clic tombe
  sur l'héritage client `zoom_in` (superposition des pourcentages 938×522 et
  de la colonne P=0). Le test vérifie qu'aucune destination du tiroir n'est
  déclenchée, mais l'écart hérité zoom/plein écran reste ouvert.
- `dead_code` Clippy sur les nouvelles méthodes de `HudState` : annotées
  `#[allow(dead_code)]` en attendant le branchement `main.rs`.

## Limites et réserves

- Aucune comparaison pixel à une capture originale (neige ou jungle) ni test
  tactile/souris réel : les verdicts « vérifié » portent sur le modèle et la
  géométrie, pas sur le rendu 1:1 observé.
- Le changement de monde n'existe pas encore dans le client : le cas
  « basculer de monde avec tiroir ouvert » est **à intégrer** (C51 +
  `main.rs`).
- Le plancher d'échelle 0,55 vient de C37 (convention client, confiance
  basse) ; la troncature `...` des compteurs est un choix client non vérifié
  sur l'original.
- Les exceptions de hauteur logique sont appliquées aux résolutions citées
  par `research/68 §1` ; toute autre résolution garde 640.
- L'héritage hors P=0 (zoom ±, plein écran, pied XP) et la superposition avec
  la colonne restent des écarts connus, non corrigés dans ce lot.

## Prochaine vérification

1. Intégrer les deux points « À intégrer » dans `main.rs` (lot coordinateur).
2. Rejouer le HUD avec cache local en lecture seule à 938×522, 1280×720 et en
   format large : ouvrir GOALS puis STUFF, cliquer chaque destination, revenir
   par Échap/fermeture, vérifier l'absence de double action et la fermeture
   des tiroirs après changement de monde.
3. Comparer les captures neige (#1/#3/#5) et jungle (#21) au client à
   résolution, langue, progression et instant identiques ; consigner les
   écarts en pixels et le protocole temporel.
