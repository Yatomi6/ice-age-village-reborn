# C45 — Objectifs localisés, progression et conditions de déblocage

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/ui_achievements.rs crates/reborn-app/src/ui_unlocks.rs et docs/progress/ui-c45.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| K initial | filtrer | aucun acquis | vide, objectif à 1/2 | vérifié earned_once |
| Seuil exact | gagner le niveau | deux succès | deux notifications | vérifié earned_once |
| Succès déjà lu | restaurer et purger comme main | aucun doublon | file vide | vérifié earned_once |
| L niveau initial | consulter | aucun ouvert | zéro | vérifié level_announcements |
| XP au seuil | avancer | une annonce, plusieurs paliers | deux ouverts, instant injecté | vérifié level_announcements |
| Maximum | ajouter XP | aucune annonce | file vide | vérifié même test |
| Table absente | consulter | aucune ligne | vide | vérifié même test |
| Palier inaccessible | lire la condition | niveau requis | clé localisée ou nombre | vérifié unlock_rows_and_lines_match_original_layout |
| Palier accessible | naviguer | destination | aucun routage confirmé | bloqué main.rs |

Les objectifs de niveau suivent AchievementDef::threshold et le statut du journal. Les noms internes et diagnostics de cache ne sont plus affichés. Compteur en titre faute de clé de liste confirmée. Lecture seule, aucune validation à annuler. Les annonces restent dans ui_completion et ui_levelup, rendu non vérifié. Échec initial corrigé avec VipLabels::from_entries. À intégrer dans main.rs (important) pour les filtres et la pagination de L : draw_achievements_page(ui,sess,start,fx,debug,Option<bool>) et draw_unlocks_page(ui,tables,level,fx,start,Option<bool>) retournent (), None affiche tout, indices bornés, remettre à zéro au changement. Tester K puis L, filtrer, défiler, revenir. Destination à relier après validation de la correspondance des paliers, sans ouvrir de panneau arbitraire. Progression partielle hors niveaux inconnue.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 200 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.

## Contrôle du lot
./dev build, ./dev smoke (120 images synthétiques, sans police ni audio) et ./dev agent check (bash tools/check.sh, dont Clippy avec avertissements et 143 tests Python) réussis. Le smoke ne visite pas les panneaux. Aucun scénario graphique ciblé exécuté. Les fonctions hors boucle hôte restent à intégrer comme indiqué dans chaque fiche.
