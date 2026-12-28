# C70 — Rétablir la fiche après entraînement

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, ui_minigames.rs et câblage main.rs si nécessaire.
M → cartes GAMES → Practice → abandon. Le focus clavier correspond à l’entraînement. Priorité au retour sur la navigation et la validation simultanées.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Chaque jeu, entraînement et abandon | Partie libérée, soldes identiques | Vérifié dans purchase_and_harvest_then_guide_place_and_sell_once_after_durable_save |
| Règles absentes ou partie active | Entrée refusée | Vérifié, même scénario |
| Retour et indice périmé | Fiche conservée | Vérifié, practice_keeps_its_card_on_return_and_rejects_stale_indices |
| Niveau insuffisant | Verrou | Vérifié, unlock_levels_come_from_21_018_rules |

Coût inconnu selon validation/11, aucun lancement payant ni confirmation de débit. Vérifier la navigation tactile sur appareil.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
