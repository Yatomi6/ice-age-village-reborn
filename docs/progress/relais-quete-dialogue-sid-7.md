# Relais · `quete-dialogue-sid-7` — Sid immobile et flèche sur la bulle

## Fait
- Contenu vérifié contre la capture du 30 décembre : portrait, bulle `28_002`,
  texte `TutorialsTutorial_Quest_QuestGiver` (3 lignes) : **conforme**, l'écart
  n°1 du propriétaire n'était pas un défaut.
- Sid immobile : l'adresse qui le relance est **`0071ee64`** (marche du
  village : `now − +0x320 > 0xfa1` → nouveau pas), pas `00499958`. Nouveau
  `Herd::update_holding(now, held)` (walkers.rs) qui rend position et direction
  de l'acteur gelé ; `Village::hold_walker` (village.rs) piloté par
  `hud.rs::draw` tant que la réplique est ouverte (`!dialogue.closed()`), donc
  le gel tombe au premier clic. Test :
  `walkers::tests::a_held_walker_keeps_its_position_and_direction`.
- Flèche : planche `28_000` animation 0 (celle de P55), `Dialogue::draw_quest_arrow`
  (intro.rs) la pose au-dessus de la bulle de quête (`quest_rect`), pointe au
  centre du bord haut. Écart 0 px mesuré sur la capture.
- Sonde retirée : l'`eprintln!` de `focus_story_actor`.
- `cargo test --locked -p reborn-app` : 153 passés, 0 échec, 2 ignorés.

## Limite / non fait
- Pas de relance interactive du niveau 2 ici : preuve = code + tests
  déterministes ; la comparaison visuelle reste au propriétaire.
- Position exacte de la flèche : `QUEST_ARROW_GAP = 0` vient de la capture
  (± 8 px), pas d'une adresse ; voir UNKNOWNS à ajouter (`U0xx` flèche
  `QuestGiver` : ancrage sur la bulle mesuré, pas sourcé).

## Suite suggérée
1. Essai propriétaire : niveau 2, achat du paresseux, glissement vers Sid →
   réplique + flèche sur la bulle de quête, Sid immobile, clic = fermeture.
2. Si la flèche est décalée, corriger `QUEST_ARROW_GAP` d'après la capture.
