# EXT12 · agent/ui-lot-ecrans-monde

Base commune bdc80975bfdcb7a7863b254fca6d4e08b3fec800. Périmètre `crates/reborn-app/src/ui_reborn.rs` et cette note.

Sources 64, 65, SRC05 et transaction.rs. Confiance élevée pour les appels Rust, limitée pour les rapprochements de variantes. Les identifiants sont ceux de la carte 64. Aucun service externe sollicité.

| Fiche fille et propriétaire proposé | Entrée et restriction hors ligne | Issue constatée et retour à vérifier |
|---|---|---|
| EXT12-A · C60 UI partagée | P41 achats/contact, P44 social/quêtes, P58 alertes diverses. Tables distinctes, correspondances fines inconnues. | Aucun répartiteur générique. Pour les fiches 5 et 7 de P12, chemin conditionnel, `ui_menu::activate` journalise seulement. Deux essais conservent Help puis 0 ferme vers village, vérifié. Prévoir un avis refermable vers l’appelant et tester chaque identifiant confirmé. |
| EXT12-B · C67 sauvegarde | P59 connexion, 60 erreur, 61 épuisement, 63 conflit, 64 récupération. Pas de fournisseur distant. `transaction::Session::open` récupère le journal local uniquement. | Aucun choix distant accessible. Conserver le local, annuler vers appelant. Tester sur copies version incompatible, métadonnées absentes et interruption avant toute publication. |
| EXT12-C · C68 confidentialité | P99 information, P14 saisie invalide, P68/69 restrictions de mini-jeu. Fiche 5 conditionnelle, aucune décision de consentement déduite. | Maintien du menu vérifié par appel direct. Relier refus et retour sans activer de service, tester profil fictif et saisie invalide. Voir aussi SRC05-04. |
| EXT12-D · C69 cinéma | P56 offre cinéma, P22 et P47 mentions vidéo distinctes, fiche 7 DLC indisponible sans preuve de lien cinéma. | Pas de lecteur appelé. Retour menu testé pour DLC seul. Prévoir annulation vers offre puis village et interruption sans crédit sur média synthétique. |

Ces fiches filles sont consignées ici pour respecter les chemins réservés. Les sorties proposées des flux absents restent à implémenter par leurs propriétaires. Pas de modification de géométrie.

Vérification synthétique en profil isolé, sans cache ni capture, avec `bash tools/agent.sh env cargo test --locked -p reborn-app ext12`. Contrôles communs du lot consignés dans la remise finale.
