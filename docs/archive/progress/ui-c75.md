# C75 — Rendre les fondus indépendants de la fréquence

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, ui_reborn.rs et câblage main.rs si nécessaire.
Après C59 e7b76ac. run_client → FrameClock → Fade → Transition::PANEL (durée existante provisoire, confiance faible pour l’original). Le village et les indications attendent la fin de l’entrée. Un dialogue fermé conserve son appui pour cette image.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Début, milieu, fin à 30, 60, 120, 144 et 2000 Hz | Une seconde cumulée, verrou puis ouverture | Vérifié, fade_is_continuous_on_reversal_and_independent_of_refresh |
| Arrêt et inversion | Opacité continue, delta nul stable | Vérifié, même test |
| Double fermeture et relâchement | Une demande sonore, clic annulé | Vérifié, closing_twice_only_requests_one_feedback_and_cancels_the_press |
| Popup devant quête et village | Priorité modale | Vérifié, modal_priority_order_matches_main_guards |

Vibration et restitution matérielle inconnues, aucune musique ajoutée. Tester sur appareil la reprise du tutoriel après une alerte. Contrôles communs du lot réussis avec ./dev build, ./dev smoke (mode 0, atlas synthétique, 120 images), ./dev agent check (tools/check.sh) et python3 tools/infra/links.py. Des avertissements de compilation subsistent.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
