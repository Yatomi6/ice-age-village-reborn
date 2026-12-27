# C57 — Préférences transactionnelles et sélection de langue

Branche agent/ui-lot-menus-vip, base f0fccd6ee47e3be9f4230a9c3bc3537ead7c4a7a.
Chemins : crates/reborn-app/src/menu.rs et docs/progress/ui-c57.md.

Source : code de ces modules, données synthétiques, recherche 64 pour les identifiants P. Confiance élevée sur les assertions locales, inconnue sur la fidélité au jeu.

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| F7 P46, audio actif | deux bascules | état initial | muet puis audible | vérifié options_restart |
| P46 sans périphérique | basculer | aucun changement | refus | vérifié options_restart |
| Mix distinct et langue | interrompre avant commit et rouvrir | ancien état | valeurs intactes | vérifié options_restart |
| R P27, rubrique 2 | police absente | garder langue et rubrique | refus intact | vérifié missing_font_preserves_selection |
| R, police disponible | changer puis revenir au guide | sélection stable | indice conservé | vérifié même test |
| Fenêtres ouvertes | changer de langue | tous textes actualisés | main actualise lang et shop_labels, titres initiaux conservés | différent, moyen, main.rs |

À intégrer dans main.rs (important). Au démarrage, Preferences::restore(&Path) -> io::Result<Preferences>, conserver les réglages moteur si absent, signaler les erreurs. Mapper master, muted, music_gain et sfx_gain et appeler Preferences::stage(map, &mut Batch) -> io::Result<()> puis commit(session) avant publication. Menu::load_checked(cache, french, prédicat de couverture de police) -> Option<HashMap<String,String>> remplace load au changement. Sur None conserver les textes, sinon reconstruire les titres et fenêtres. Tester F7, R, retour F1, relance et mix sur périphérique. Seuls FR/EN et volume global, muet, langue sont exposés actuellement. Musique et effets séparés, autres langues et couverture réelle des glyphes bloqués côté hôte. Aucun réglage de notification identifié. Vide et erreur de langue refusés par lecture et clé requise. Interruption testée avant publication uniquement.

Contrôle local : rustfmt --edition 2021 ciblé puis bash tools/agent.sh env cargo test --locked -p reborn-app — test result: ok. 189 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.03s.

Non vérifié : comparaison visuelle à 1280×720, 938×522 et format large, souris, tactile, relâchement hors cible et interruption système. Aucune paire synchronisée exploitable établie, écart en pixels inconnu. Rejouer après intégration à langue, caméra, progression et instant identiques, sans masque.
