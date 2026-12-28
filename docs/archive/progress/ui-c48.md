# C48 — Fiche contextuelle en lecture seule, à intégrer

Branche `agent/ui-c48-c50-c52`, base commune `36343c5e9ec8ef94c8e011a5d0d9db761581bb56`. Périmètre limité à `crates/reborn-app/src/scene_ui.rs` et à cette note. C38 (6980cef) et C37 (5077a16) vérifiés dans l'ascendance. Présentation originale, dimensions de mise en page locales. Inventaire 2 descriptif, sans paire comparable. Le cache 22.pak_000 confirme la clé MessageContextButtonBuy. Le devis membre 1 reste indicatif (research/24 et Simulation::quote, confiance moyenne pour le rôle). Aucun achat, aucun décodage des octets opaques.

| Accès et état | Action | Attendu | Observé | Source et confiance | Verdict et reproduction |
|---|---|---|---|---|---|
| Village P6, deux objets | B puis A, échéance modifiée | dernière cible | A conservée | PlacedObject, haute | vérifié, rapid_switch_hidden_and_removed |
| Village, objet masqué | sélectionner avec visibilité fausse | aucun choix | None | Target, haute | vérifié sur entrée, rapid_switch_hidden_and_removed |
| Village, A retirée | relire le même indice | fermeture | résolution vide malgré B | Target, haute | vérifié modèle, même test |
| Fiche, caméra mobile | décaler puis sortir et revenir | suit le point visible | boîte bornée, hors champ vide | Viewport, haute | vérifié géométrie 938×522, 1280×720, 3440×1440, camera_reprojects_and_clips_card |
| Animal, habitat, objet | demander devis ou refus | conserver montant et devise connus seulement pour animal | conforme, refus vide | type 0 du cœur, hab_ research/24, moyenne | vérifié, quote_refusal_never_becomes_an_upgrade_or_free_offer |
| P109, famille inconnue | ouvrir une amélioration refusée | refus motivé, niveau, plafond, coût et gain établis | aucune commande disponible | research/64 et Simulation, haute sur absence | bloqué, inspecter quote et Stage |
| P6, retour, double appui, interruption | ouvrir puis fermer | fiche et retour village | marqueur seul | main.rs, haute | différent, cliquer une entité |

## À intégrer

Défaut majeur dans main.rs, boucle village après world_click. Conserver scene_ui::world::Target::select(&[PlacedObject], usize, bool) -> Option<Target> avec visibilité du rendu. À chaque image remplacer selected par target.resolve(&objects) -> Option<usize>, effacer la cible sur None, retour ou retrait explicite. Refaire la sélection après déplacement volontaire. Deux exemplaires identiques au même emplacement restent indiscernables. Avant les panneaux, appeler world::draw_card(&Ui, &Simulation, &Catalog, &Target, [f32;2]) -> Option<Rect> avec iso en pixels, réserver la zone retournée aux interactions de fiche. None si hors champ ou données manquantes. Tester après branchement A puis B, panoramique, retour, vente et réouverture. P109 et état familial restent bloqués côté reborn-core, impact majeur. Stage est un paramètre de récolte. Aucun lien prouvé avec le niveau individuel.

Commandes exécutées avec succès — `rustfmt --edition 2021 crates/reborn-app/src/scene_ui.rs` (formatage antérieur hors lot conservé), `bash tools/agent.sh env cargo test --locked -p reborn-app`, `./dev build`, `./dev smoke` (120 images synthétiques, sans police ni audio du cache), `./dev agent check` (inclut `bash tools/check.sh`). Avertissements de compilation. Données de test synthétiques. Souris et tactile physiques, rendu comparé à instant, caméra, langue et progression identiques, animations et écarts en pixels non vérifiés. Aucun masque. 166 tests client réussis.
