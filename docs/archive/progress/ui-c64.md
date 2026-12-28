# C64 — Brouillon du nom et position des actions avec clavier

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/ui_menu.rs et docs/progress/ui-c64.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| B Status | consulter | état courant | niveau XP devises objets succès, pas de nom ni jauges | différent, majeur, scene_ui::draw_page |
| P51 vide | revoir | refus | Empty | vérifié name_review |
| P51 espaces | revoir | refus | Empty aussi pour espace insécable | vérifié name_review |
| Texte NFC et décomposé | confirmer à limite injectée | conserver les octets | intact une fois | vérifié name_review |
| Dépassement | revoir | refus | TooLong | vérifié name_review |
| Limite réelle absente | revoir | bloquer | UnknownLimit | bloqué pour le jeu, name_review |
| Après revue | annuler ou rééditer | aucune mutation | aucune commande | vérifié name_review |
| Clavier sur boutons | repositionner | rester visible ou refuser | rangée remontée ou None | vérifié keyboard_overlap aux trois tailles dont 1920×800 |

À intégrer dans main.rs. Depuis Status, alimenter identity::Editor::edit(&str), review(Option<usize>) -> Result<&str,Error> avec limite en octets validée par le modèle, confirmer par confirm() -> Option<String> à transmettre au cœur, cancel() au retour. actions(Bounds, basChamp, hautClavier) -> Option<Bounds> également pour les clics, fermer le clavier si None. Tester B → saisie → clavier → annuler → rouvrir. Aucun écrivain de nom identifié. parse_player accepte jusqu’à 32 octets pour le nom du joueur, sans preuve que cette limite régisse le village. Limites de test synthétiques, aucune règle originale inférée. Jauges, clavier réel, liaison profil et sauvegarde bloqués.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 193 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.
