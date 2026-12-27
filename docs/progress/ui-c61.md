# C61 — Refuser les retours d’horloge et conserver le calendrier en cas d’erreur

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/ui_vip.rs et docs/progress/ui-c61.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| P22 veille | réclamer avant puis à minuit UTC | deux jours distincts | 1 puis 2 | vérifié midnight_and_rollback |
| Déjà récupéré | double puis recul | refus sans écriture | historique intact | vérifié même test |
| Jour manqué | prévisualiser puis réclamer | accord avec le cœur | retour jour 1 | vérifié même test |
| Erreur de publication | réessayer | conserver tous les champs | état intact | vérifié même test |
| Relance | relire | état réclamé | conservé | vérifié daily_state_roundtrips_through_atomic_sidecar |
| E vide | ouvrir | liste vide | aucune ligne | vérifié concurrent_deadlines |
| Deux thèmes | afficher | deux lignes | ordre conservé | vérifié events_use_localized_titles_and_skip_unknown_themes |
| Deux échéances | avant, à et après fin | zéro sans débordement | conforme | vérifié concurrent_deadlines |
| Offre temporaire sans date | demander décompte | inconnu | None | bloqué pour données réelles |

Correction branchée dans draw_daily_tab et on_click. Auparavant retour temporel accepté et erreur effaçant les dates (majeur). Le cœur seul calcule le cycle. Aucun crédit de devise. Annulation sans objet avant clic, aucune demande en attente. Échec initial de compilation corrigé par clone du calendrier. À intégrer pour les offres et événements : main.rs doit affecter vip_screen.calendar (Option<EventCalendar>) après set_window(theme, DateWindow) -> bool, ignorer les thèmes refusés. draw_events_tab reçoit déjà now_ms. Sans fenêtre active, masquer le décompte et conserver le catalogue. Rejouer E avec deux fins distinctes. EventDef.a/b/c ne prouvent aucune date. Calendrier complet et récompenses chiffrées non vérifiés.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 195 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.

Complément après C45 : events_use_localized_titles_and_skip_unknown_themes vérifie les titres de deux événements simultanés avant ouverture, à l’ouverture et aux deux fins exclusives. layout_respects_hitbox_and_stays_inside_panel contrôle la géométrie des onglets, des cartes et du bonus à 938×522, 1280×720 et 1920×800. Même commande cargo, 200 réussites et un test ignoré. Aucun horaire réel injecté.
