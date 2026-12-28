# C63 — Catalogue hors ligne et résultats simulés à usage unique

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/ui_vip.rs et docs/progress/ui-c63.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| P90 pièces et glands | changer de catalogue | clés distinctes | noms localisés, absents ignorés | vérifié iap_pack_labels_and_daily_keys_are_localized |
| Prix inconnu | ouvrir | aucun achat | ConnectionFailed sans demande | vérifié offline_catalog |
| Demande en attente | nouvelle demande | refus | Buying | vérifié même test |
| Annulation | confirmer tardivement | ignorer | None | vérifié même test |
| Résultat futur | injecter hors ordre | ignorer | None | vérifié même test |
| Restauration | confirmer puis restaurer | seul retour adapté | Complete une fois | vérifié même test |
| Confirmation en double | rejouer | ignorer | None | vérifié même test |
| Refus | terminer | aucun crédit | Cancelled | vérifié même test |
| Indisponibilité | terminer | aucun crédit | ConnectionFailed | vérifié même test |

Prérequis C62 3bbc4bb. Dans draw_iap_tab, les boutons permettant de sélectionner directement un succès ont été retirés (fausse confirmation majeure). Mode hors ligne signalé par la clé réseau de IapState dans le bandeau et la fiche si traduite. Aucun accès au portefeuille. Le fournisseur simulé est testé avec des prix synthétiques. Le client ne possède aucun prix confirmé, les parcours positifs et la restauration restent limités au test. Pas de branchement de facturation. Rejouer V → offres → deux devises → fiche → fermer. Captures 18 et 19 non vérifiées.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 198 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.
