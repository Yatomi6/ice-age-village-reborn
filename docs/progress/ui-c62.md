# C62 — Détail paginé des avantages et niveau maximal VIP

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/ui_vip.rs et docs/progress/ui-c62.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| V P103 avant seuil | consulter | aperçu verrouillé | preview | vérifié tier_boundaries |
| Seuil exact | consulter | actif, départ de jauge | seuil courant exact | vérifié même test |
| Dernier seuil | consulter | maximum | highest vrai | vérifié même test |
| Palier inconnu | consulter | ne rien attribuer | aucune ligne ni maximum | vérifié même test |
| Catalogue vide | consulter | aucun avantage | liste vide | vérifié même test |
| Texte long | ouvrir | plusieurs lignes | dépasse une page | vérifié même test |
| Fiche ouverte | avancer puis fermer | retour sans perdre le défilement | sélection et position intactes | vérifié detail_return |

Branché dans draw_vip_tab et on_click. Un texte manquant pouvait annoncer le maximum (majeur), le bandeau de verrouillage recouvrait la jauge. Le détail avance au clic puis revient à la liste, la croix revient immédiatement. Le cœur fournit les avantages en lecture seule. Pas de transaction à annuler. Capture 17 non vérifiée. Le compteur acorns utilisé par le client reste à confirmer. À intégrer dans main.rs si fermeture clavier directe : appeler VipScreen::benefit_action(Selection::Close) -> bool avant fermeture, fermer seulement si faux. Rejouer V → ligne → Échap. Mot isolé très long encore tronqué par fit_text.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 197 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.02s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.
