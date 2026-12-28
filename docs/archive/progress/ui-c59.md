# C59 — Isoler les réponses par fenêtre

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, ui_reborn.rs et câblage main.rs si nécessaire.
layers reconstruit les priorités. Collection (acknowledge/back), quête (Advance/Cancel/Confirm), confirmation d’achat (PurchaseState) et vente (sale) ont des gestionnaires distincts. Aucune correspondance certaine avec P17/40/49/55/79.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Quête, confirmation puis popup | Focus vide, retour sur popup seule | Vérifié, alerts_keep_their_own_details_and_require_release |
| Maintien et réouverture | Nouvelle réponse après relâchement | Vérifié, même test |
| Achat | Demande distincte avant exécution | Vérifié, shop_purchase_requires_a_distinct_confirmation |

La vente conserve son raccourci dédié. Tester ensuite la navigation de chaque variante au clavier physique. Les détails appartiennent à leur fenêtre pour éviter qu’un retour ferme celle du dessous.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
