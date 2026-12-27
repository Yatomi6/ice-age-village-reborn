# C50 — Bulles du monde, à intégrer

Branche `agent/ui-c48-c50-c52`, base commune `36343c5e9ec8ef94c8e011a5d0d9db761581bb56`. Périmètre limité à `crates/reborn-app/src/scene_ui.rs` et à cette note. C48 vérifié au commit parent 8dc95d336273bb53d67c2e9db7943662f2dde50f. L'ordre des objets du village et les dimensions des bulles viennent de main.rs, confiance haute pour ce client. Un geste est annulé si sa projection change. La fiche donne priorité au temps restant sur la catégorie. Aucun panneau attribué par déduction.

| Accès et état | Action | Attendu | Observé | Source et confiance | Verdict et reproduction |
|---|---|---|---|---|---|
| Village, deux bulles superposées | viser le centre, masquer le premier plan | dernier dessiné puis suivant visible | indices 0 puis 1 | tri village, haute | vérifié à 938×522, 1280×720, 3440×1440, overlap_hits_last_drawn_visible_bubble |
| Production à échéance, future ou absente | injecter maintenant, +1 ms, échéance vide | prête, 1 s, rien | conforme | Game::ready_count, haute, arrondi UI local | vérifié, zero_countdown_and_double_release_credit_once |
| Bulle prête | relâcher deux fois puis retoucher avec liste périmée | un seul crédit | +13 synthétique, bulle retirée | Game::collect, haute | vérifié hors Session, même test |
| Caméra mobile | décaler de 2 px durant le geste | annulation | Cancelled | BubbleInput, haute | vérifié, camera_move_exit_and_cancel_consume_press |
| Sortie, interruption puis reprise | sortir ou annuler et relâcher | aucune activation | conforme | PointerEvent, haute | vérifié, même test |
| Village actuel | cliquer centre bulle isolée à échelle 1 | collecte | 26 px de décalage hors rayon 18 px | main.rs, haute | différent, comparer nearest_object_hit et dessin |
| P85 | ouvrir depuis un producteur | destination établie | aucun appel identifié | research/64, moyenne | inconnu, inspecter Panel |
| P86 | ouvrir variante | condition propre | aucune règle établie | research/64, moyenne | inconnu, inspecter Panel |

## À intégrer

Écart majeur dans main.rs. Après HUD et exclusions modales, avant nearest_object_hit, construire world::bubbles(&Game, f32, Fn(usize,&PlacedObject)->Option<[f32;2]>) -> Vec<Bubble> depuis scale et iso en pixels, None pour les masqués. Router les gestes vers BubbleInput::default() persistant, read(PointerEvent,&Game,&[Bubble]) -> PointerOutcome. Seul World sur Down laisse passer le clic sol. Envoyer Cancel sur retour ou interruption. Sur Activate(i) appeler une fois sess.collect(i, Stage::Base), conserver son et mise à jour des compteurs uniquement sur succès. Recalculer après mutation et mouvement, remplacer la boucle de dessin par draw_bubbles(&Skin,&[Bubble],[f32;2]) -> bool (survol). Tester en Session le double toucher et le solde avant/après, y compris refus sans son. Geste entier non observé en application. Aucune capture attribuée.

Commandes exécutées avec succès — `rustfmt --edition 2021 crates/reborn-app/src/scene_ui.rs` (formatage antérieur hors lot conservé), `bash tools/agent.sh env cargo test --locked -p reborn-app`, `./dev build`, `./dev smoke` (120 images synthétiques, sans police ni audio du cache), `./dev agent check` (inclut `bash tools/check.sh`). Avertissements de compilation. Données de test synthétiques. Souris et tactile physiques, rendu comparé à instant, caméra, langue et progression identiques, animations et écarts en pixels non vérifiés. Aucun masque. 169 tests client réussis.
