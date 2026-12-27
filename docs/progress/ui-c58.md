# C58 — Lecture des pages locales et retour après annulation

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/ui_menu.rs et docs/progress/ui-c58.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| F1 P91 texte long | défiler au-delà de la fin | dernière fenêtre complète | 197 à 199 sur 200 | vérifié reading_history |
| P25 puis P108 | charger chaque contact | routes distinctes | même table, piles distinctes par entrée | vérifié local_pages et reading_history, différence de contenu inconnue |
| P34 | crédits absents puis présents | refus puis lecture | None puis texte | vérifié local_pages |
| P26, P114, P115 | lien indisponible | refus | aucune intention | vérifié reading_history |
| Chaque sous-page | annuler avant ouverture | rester sur place | confirmation vide | vérifié reading_history |
| Chaque sous-page | confirmer deux fois puis retour | une intention et position d’origine | une seule, ligne 197 | vérifié reading_history |

À intégrer (majeur). Seul Guide est accessible par F1, activate laisse les cibles indisponibles. Dans main.rs conserver reading::Reader, appeler open(Page) après Page::content(cache,lang,topic) -> Option<String> (None désactive). Après wrap_guide_body appeler visible(lignes, capacité, delta) -> tranche, back() -> bool avant fermeture. request_link(disponible) -> bool, confirm() -> Option<Page> à consommer localement, aucun fournisseur réel. Tester Guide → crédits → retour et les deux contacts avec annulation. Politique et notices limitées aux clés du dossier, contenu et actions réels non vérifiés. Aucune transmission.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 191 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.02s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.
