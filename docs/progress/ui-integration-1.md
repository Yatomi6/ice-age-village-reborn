# IC1 — câblage du client Linux

27 décembre 2026 · branche `agent/ui-integration-1` · base `34a1524fffd41d579822f8dd3e3d1e42eca84261`

Changements dans `crates/reborn-app/src/{main,scene_ui,ui_hud}.rs`. Les commits
`3a0c724` et `86d7cc3` couvrent la boucle de jeu puis le menu, les contrôles
de saisie et le scénario transactionnel. Aucun changement de format, du cœur
ou des lots C42, C46 et C53. Les données de test sont synthétiques.

## Appelants vérifiés par grep et lecture

| Lot | Appelant dans main.rs et délégations |
|---|---|
| C36 | `layers` reconstruit `Navigation` à partir des états réels. `Window`, `Detail`, `Back`, `wheel` et `world_receives` déterminent la priorité. `Gesture::read` conserve la capture entre images, passe `PointerEvent` à `Navigation::pointer`, contrôle `PointerOutcome` et `DRAG_THRESHOLD`. `Controls::read` et `Rows::clicked` dans scene_ui utilisent les deux extrémités, `ScreenMap` et la sélection capturée. Plusieurs contacts annulent le geste. |
| C37–38 | `hud_label_scale`, chargement, objectifs, `Ui::fit`, `Reading::draw` et `renderable` utilisent `label_scale`, `MIN_LABEL_SCALE`, `fit_label`, `wrap_label`, `replace_missing_glyphs` et `MessageQuestionMark`. `draw_hud` applique `ClipStack` et `Clip` à la jauge et aux libellés imbriqués dans la colonne. `village_controls` suit `HudLayout::controls`. Commandes HUD vers `toggle_goals`, `toggle_tools`, changement de vue ou panneau vers `close_drawers`. |
| C39 | `menu_action` traite `MenuOutcome` et délègue à `activate`. Boucle principale avec `selected_action`, `focus_lost`, `back_target`, `back`, `transition_locked`, `input_ready`, `world_receives_input`. Seule la demande de fermeture système alimente `ExitRequest`. |
| C40–41 | Entrée, Buy et Confirm vers `confirm_shop_purchase`. `PurchaseState::request` relit `PurchaseOffer`, `placement_capacity`, `purchase_summary` et `PurchaseSummary`. `draw_shop` présente déjà le devis. `ArmedPurchase`, `PurchaseOutcome` et `PurchaseRefusal` commandent confirmation, annulation et refus. Le deuxième appui reprend un instantané à l’heure courante de la session, vérifie encore le devis, appelle `buy_and_place` et `collection_event`, puis `persist_snapshot` avant remplacement de la session. Aucune soustraction dans le rendu. Le cœur vérifie la cellule du curseur même si une autre cellule est libre. |
| C43–44 | `CollectionsState` pilote les onglets et sélections. `collection_progress` délègue au module de complétion. Entrée consulte `collection_rows`, `collection_row`, `RewardStatus` et `world_reward_blocked`. P=30 reste dans `ui_shop::draw_collections`. `CompletionQueue::new/resumed`, `on_rewards` après achat ou placement, `notify` pour succès. La boucle utilise `front`, `is_empty`, `acknowledge`, `back` et `share_target`. Le partage reste local. |
| C45 | `ProgressPage` borne l’indice selon les lignes filtrées, revient au début au changement de filtre ou de panneau. Tab parcourt tout, acquis, restant. Flèches et molette défilent. `draw_achievements_page` et `draw_unlocks_page` reçoivent le filtre. Aucun saut vers un palier. |
| C48, C50, C52 | `Target::select/resolve` conserve l’identité et vérifie la cible. `world::draw_card` reçoit la projection courante, `project_groups(&vip_data.projects)` et `None` pour le niveau terminé inconnu. `world::bubbles`, `BubbleInput::default/read` et `draw_bubbles` précèdent le traitement du sol. `collect_once` centralise l’unique appel `sess.collect(i, Stage::Base)` et les sons après succès. `nearest_object_hit` reste le calcul géométrique des ancres, `Navigation::world_click` filtre le résultat avant `WorldClick`. |
| C57 | Au démarrage `Preferences::restore` puis `apply_mix` pour master, muted, music_gain et sfx_gain. `publish_preferences` fait stage puis commit avant publication. `Menu::load_checked` contrôle les glyphes des clés de continuation et de repli. F7 puis R change de langue. |
| C58 | `Reading::open/draw` relie `Reader`, `Page::content`, `open`, `visible`. Guide avec flèches horizontales pour les rubriques, verticales pour défiler, Entrée pour les crédits. Les contacts et la politique dépendent du contenu local. `back` remonte l’historique. `request_link` et `confirm` n’ouvrent aucun fournisseur. |
| C61–63 | `event_calendar` lit 21_014, applique `set_window` aux fenêtres fournies et affecte `vip_screen.calendar`. Aucune date attestée, donc itérateur vide. `benefit_action(Selection::Close)` avant fermeture directe. `ui_vip::on_click/draw` gèrent le fournisseur local et `IapState`. Échap ferme d’abord la fiche d’offre. |
| C64 | B puis Entrée ouvre `NameInput`, avec `identity::Editor::edit/review/confirm/cancel` et `identity::actions`. Retour annule. Le client transmet `None` pour la limite inconnue. Aucun nom écrit. |
| C72 | Déclarations `mod ui_levelup` et `mod ui_online_store`. Les tests sont compilés avec le client. P=11 attend un parcours établi, P=29 les boutons de P=30 et un catalogue confirmé. |

## Vérifications

| Cas | Attendu | Observé et verdict |
|---|---|---|
| Pause et modales | Retour distinct de fermeture et sortie, aucune action sous la fenêtre | Conforme, `menu_back_close_and_exit`, `modal_capture_and_back_do_not_leak`, essai H et souris |
| Deux notifications | Une attribution, deux fenêtres ordonnées | Conforme, `collection_and_achievement_share_one_credit` et tests C44 |
| Achat | Changement de devis ou annulation sans débit, erreur d’écriture sans mutation | Conforme, `shop_purchase_requires_a_distinct_confirmation` et `purchase_and_harvest_publish_once_after_durable_save`. Le test refuse une destination d’écriture, compare les instantanés, puis relit la carte après succès |
| Cible et collecte | Geste annulé après déplacement, un seul revenu | Conforme en tests `camera_change_and_collection_release` et achat-collecte avec horloge injectée. Fiche et changement de zoom observés. Collecte graphique non vérifiée faute de bulle prête |
| Filtres et nom | Indices bornés, pas de publication sans règle connue | Conforme, `progress_filters_reset_and_bound_both_pages`, `keyboard_name_requires_confirmed_limit`, saisie et annulation observées |
| HUD et langue | Tiroir en un clic et préférence conservée | Observés au lancement et à la relance. Boutique, détail et refus de solde, aide, VIP, message hors ligne et retour au catalogue également observés |
| P=11 et P=29 | 14 et 17 tests | Tous réussis. Parcours graphiques non vérifiés |

Commandes exécutées dans le worktree isolé, Cargo direct via `bash tools/agent.sh env`.

- `cargo test --locked -p reborn-app` donne 238 réussites et un audit ignoré. Rejoué séparément avec `REBORN_AUDIT_TABLES=~/iav-cache/tables` et `cargo test --locked -p reborn-app project_table_links -- --ignored`, réussi.
- `cargo test --workspace --locked` donne 438 réussites et trois tests facultatifs ignorés.
- `./dev build`, `./dev smoke` (120 images synthétiques), `cargo build --release --locked -p reborn-app` et `./dev agent check` réussis. Ce dernier exécute `bash tools/check.sh`, dont Clippy avec avertissements et 143 tests Python. Des avertissements de code inutilisé persistent, notamment pour C72.
- `./dev run ~/iav-cache` avec Xvfb privé 1280 × 720, rendu logiciel, mode 2, audio désactivé et `XDG_STATE_HOME` temporaire. Captures et journaux hors Git. Comparaison pixel à pixel, matériel tactile, clavier virtuel, mix audio et reprise après défaillance disque tardive non vérifiés.
- Relecture de `.gitignore`, `tools/infra/guard.py`, index par chemins, `git diff --cached`, `./dev guard`, `./dev agent conflicts --mine` et contrôle final par `./dev agent finish`.

Les premiers essais ont révélé un ancien test HUD supposant une réduction illimitée, des détails de panneau prioritaires sur une modale et une fixture d’achat sans courbe XP puis verrouillée. Le test vérifie maintenant le plancher et la troncature. Seuls les détails du sommet sont actifs. La fixture utilise une courbe et une offre synthétiques accessibles.

## Suite pour l’intégrateur

Après C42, revoir les sélections et la confirmation de placement dans ui_shop, notamment le motif lors d’une collision au curseur. Après C46 et C53, rejouer Échap et la capture sur les détails nurserie et les dialogues de quête. Les écrans hérités gardent des libellés de repli et certaines ressources absentes. Aucune parité visuelle certifiée. Les profils temporaires ne contiennent aucune donnée à intégrer.
