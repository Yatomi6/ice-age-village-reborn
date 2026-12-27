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

Correction branchée dans draw_daily_tab et on_click. Auparavant retour temporel accepté et erreur effaçant les dates (majeur). Le cœur seul calcule le cycle. Aucun crédit de devise. Annulation sans objet avant clic, aucune demande en attente. Échec initial de compilation corrigé par clone du calendrier. À intégrer pour les offres et événements : main.rs doit fournir des échéances confirmées à draw_events_tab, remaining_ms(Option<u64>, now_ms) -> Option<u64>, masquer si None. Rejouer E avec deux fins distinctes. EventDef.a/b/c ne prouvent aucune date. Calendrier complet et récompenses chiffrées non vérifiés.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 195 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.
