# C56 — Relancer le chargement local incomplet

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, scene_ui.rs et câblage main.rs si nécessaire.
main → run_client → récupération ou titre. Le verrou et les textures sont relâchés avant la reprise. La visionneuse explicite reste disponible.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Aucun atlas, retour ou réessai | Commandes séparées | Vérifié, recovery_empty_partial_ready_and_input |
| Monde ou session absents puis présents | Titre bloqué puis autorisé | Vérifié, partial_startup_retries_until_world_and_session_are_ready |
| Carte illisible | Aucun démarrage neuf | Lecture de run_client, injection de panne à vérifier |
| Chargement lent | Attente de la fin de lecture | Ordre du code vérifié, durée inconnue |

Import externe et téléchargement indisponibles. Vérifier la récupération graphique après remplacement d’un cache partiel. La barre du titre représente la transition locale.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
