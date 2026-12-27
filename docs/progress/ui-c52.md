# C52 — Bâtiments et projets, à intégrer

Branche `agent/ui-c48-c50-c52`, base commune `36343c5e9ec8ef94c8e011a5d0d9db761581bb56`. Périmètre limité à `crates/reborn-app/src/scene_ui.rs` et à cette note. Parent C50 f8c16cb14a5e34e98bb63d3bd3351226e53f908d, C48 8dc95d3 vérifié. Panel::Shop et Panel::Events existent. VipData::load lit 21_016 et ui_vip::event_rows présente le prix de la première étape. Ce prix ne prouve ni le coût courant ni le solde. Aucune destination Home Tree établie dans Panel.

| Accès et état | Action | Attendu | Observé | Source et confiance | Verdict et reproduction |
|---|---|---|---|---|---|
| Catalogue, marché et projets | joindre les identifiants | correspondance exacte | 4 objets communs sur 10 groupes | parseurs 21_001, 002, 016, haute sur ce cache | vérifié, project_table_links |
| Village, projet absent | liste vide ou nom voisin | bâtiment seul | None | Target::project, haute | vérifié, project_requires_exact_entity_and_keeps_context |
| Fiche, coût inconnu | progression absente, étape dupliquée ou invalide | aucun prix | None | research/24 §5, moyenne | vérifié, completed_step_looks_up_only_next_cost et test précédent |
| Fiche, étape terminée fournie | injecter étape 1 | niveau 1 et tarif de 2 | conforme en mémoire | research/24 §5, moyenne | vérifié sur donnée synthétique, completed_step_looks_up_only_next_cost |
| Dernière ligne connue | examiner la suite | aucun prix sans preuve | aucun statut final inféré | projects.rs, haute | vérifié modèle, même test |
| Fiche, retour | lire le projet puis reprendre | conserver cible, invalider après remplacement | conforme en mémoire | Target, haute | vérifié, project_requires_exact_entity_and_keeps_context |
| P10, arbre | chercher ouverture depuis le village | lien démontré | aucune route identifiée | research/64, moyenne | inconnu, inspecter Panel et world_click |
| P47, marché ou projet | chercher correspondance | distinguer les deux | tables distinctes, destination ambiguë | research/64, moyenne | inconnu, inspecter event_rows et Panel::Shop |
| Projet réel | contribuer ou terminer | état fourni par le cœur | progression et transaction absentes | Simulation, haute | bloqué, inspecter simulation.rs |

## À intégrer

Dans main.rs après VipData::load préparer reborn_core::vip::project_groups(&vip_data.projects). Signature finale étendue depuis C48 pour la boucle village, world::draw_card(&Ui, &Simulation, &Catalog, &Target, [f32;2], &[ProjectGroup], Option<u32>) -> Option<Rect>. Fournir les groupes et None tant que le cœur ne donne pas le niveau terminé de cette cible. Les données manquantes masquent la ligne ou la fiche. Le titre générique localisé est un choix de présentation. Aucun tarif de projet affiché sans devise établie. Tester un bâtiment lié puis un autre sans projet, ouvrir les événements et revenir, vérifier la cible et le solde. Défaut majeur actuel dans main.rs, seule la sélection au sol est visible. Contributions, plafond et achèvement réels bloqués côté cœur. Double activation et annulation de contribution sans objet en lecture seule. Pas de capture attribuée. Même boîte que C48 aux trois formats, rendu du texte non vérifié.

Commandes exécutées avec succès — `rustfmt --edition 2021 crates/reborn-app/src/scene_ui.rs` (formatage antérieur hors lot conservé), `bash tools/agent.sh env cargo test --locked -p reborn-app`, `./dev build`, `./dev smoke` (120 images synthétiques, sans police ni audio du cache), `./dev agent check` (inclut `bash tools/check.sh`). Avertissements de compilation. Données de test synthétiques. Souris et tactile physiques, rendu comparé à instant, caméra, langue et progression identiques, animations et écarts en pixels non vérifiés. Aucun masque. 171 tests client réussis, un audit facultatif ignoré puis réussi séparément avec `bash tools/agent.sh env env REBORN_AUDIT_TABLES="$HOME/iav-cache/tables" cargo test --locked -p reborn-app project_table_links -- --ignored --nocapture`.
