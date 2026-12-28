# C47 — Conserver le nid prêt

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, ui_nursery.rs et câblage main.rs si nécessaire.
Nurserie P2, Entrée ou action tactile → nursery_activate. Le détail reste sur le nid choisi, les flèches ne changent plus la cible.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Œuf avant échéance ou famille absente | Accès refusé | Vérifié, placement_reopens_only_for_a_ready_nest_with_family |
| Échéance, répétition, reprise | Même décision en lecture seule | Vérifié, même test |
| Abandon du détail | Fermeture sans écriture | Lecture de DetailClose, parcours inconnu |
| Place insuffisante et dernier membre | Pas de transaction disponible | Bloqué |

Prévoir Session::place_hatched(slot: usize, baby_id: i64) -> Result<FamilyProgress, PlacementError> depuis nursery_activate sur validation du détail. Tester refus sans place, reprise et double validation atomique. L’échéance réelle manque aussi. Premier build en échec sur un appel de test, corrigé en retournant la décision.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
