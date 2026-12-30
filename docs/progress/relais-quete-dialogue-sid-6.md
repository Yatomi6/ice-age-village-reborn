# Relais · `quete-dialogue-sid-6` — réplique de Sid pendant le mouvement de caméra

## Fait
- Cause n°1 trouvée par lecture de `hud.rs::draw` : le bloc de la réplique était
  le **dernier** de `draw`, derrière cinq sorties anticipées (`second.shows_lines()`,
  `!draws_p0_layer(...)`, `Stage::Market` → `market.draw`, `level_up_open()`,
  `labels.font()` absent). Après l'achat du paresseux, le dessin sortait avant.
- Cause n°2, le moment : la condition était « file P55 finie » (retour au village).
  Elle devient le **glissement** `00869bcc` armé par `004e8604` → `006f3dfc(0)`
  → `006f611c` (`Pan::glide`, acteur 0 seulement).
- Correctif : `sid_glide: Cell<bool>`, `arms_the_sid_glide(actor)`,
  `quest_greeting_due(sid_glide, offerte, montrée)`, bloc remonté juste après le
  second dialogue (donc dessiné pendant le mouvement de caméra).
- Sondes `U042` retirées de `hud.rs` (`point`, `quest_diag`) et `intro.rs`.
- Tests : `the_sid_greeting_comes_once_while_the_camera_slides_to_sid`.
  `cargo test --locked -p reborn-app` : 152 passés, 0 échec, 2 ignorés.
  Détail dans `research/206-quete-dialogue-sid-6.md`.

## Limite / non fait
- Pas de relance interactive du niveau 2 (même limite qu'au lot -5) : la preuve
  est le code + les tests déterministes. La comparaison visuelle avec l'original
  reste à faire par le propriétaire.

## Suite suggérée
1. Essai propriétaire : niveau 2, achat du paresseux, dialogue Manny ↔ Sid, puis
   la réplique de Sid doit apparaître **pendant** le glissement, une seule fois,
   et partir au premier clic sans ouvrir P24.
2. Si elle manque encore, vérifier `quest_offer` (`006c57b8` → `0071eae8`) : la
   réplique exige une bulle de quête posée sur l'acteur.
