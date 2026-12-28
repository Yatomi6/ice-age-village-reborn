# C54 — Écarter les réponses périmées

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, ui_quests.rs et câblage main.rs si nécessaire.
Journal → apply_quest_flow_input. Dialogue et notifications lisent le même marqueur que quests::status_completed. Simulation::reward crédite automatiquement.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Intro, objectif, destination, retour | Ordre conservé | Vérifié, destination_and_flow_transitions_are_explicit |
| Deux réponses successives | Page obsolète ignorée | Vérifié, test de parcours dans main |
| Statut en cours puis terminé, recharge | Notification unique | Vérifié, completion_is_unique_across_polling_and_reload |

Premier essai erroné avec le champ flag, corrigé avec le marqueur de fin. Reprise exacte de chaque page inconnue, vérifier la persistance du dialogue et la transaction de récompense en intégration. Les textes paramétrés restent ceux de la table.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
