# 209 — Réplique de Sid : Sid immobile, flèche sur la bulle (lot `quete-dialogue-sid-7`)

## 1. Contenu (comparé à la capture propriétaire du 30 décembre, 1305 × 662)
- Même portrait (Sid, anneau blanc, à gauche), même bulle bleue `28_002`
  58/59/60, même texte anglais sur 3 lignes : « Swing by so we can put our
  brilliant heads together and figure out where to start! » = valeur `.LANG`
  de `TutorialsTutorial_Quest_QuestGiver` (clé du widget, research/193).
  Rien à corriger : la fenêtre est la bonne, l'écart n°1 du propriétaire était
  un doute, pas une erreur.
- Manquait la **flèche** orange pointant vers le bas sur la bulle de quête
  (nid d'oiseaux, bas de l'écran) : elle occupe x ≈ 0,68 × largeur, y ≈ 445
  sur 662, la queue touchant le bord haut de la bulle.

## 2. Sid qui bouge encore : adresse qui le relance
`00499958` (village.rs `focus_story_actor`) appelle `herd.stop`, qui ne touche
pas `+0x320` (déjà établi, lot -4). C'est **`0071ee64`** (la marche du
village, `walkers.rs::update_holding` aujourd'hui) qui remet le porteur en
marche dès que `now − +0x320` dépasse `0xfa1` ms (`IDLE_MS`) : d'où un Sid qui
repart sous sa bulle 4 s après son arrêt. Correctif : tant que la réplique
`QuestGiver` est ouverte, `0071ee64` est **sauté pour l'acteur qu'elle
désigne** (`Herd::update_holding(now, held)` rend la position et la direction
d'avant l'image). Le gel est posé par `hud.rs::draw` (`scene.hold_walker`) et
tombe au premier clic (`Cursor::Closed`).

## 3. La flèche de ce moment
Planche `28_000`, **animation 0** (la seule : UI+0x1758, boucle de `005f1250`,
avancée par `0049d4c8` via `008569e8`), celle du widget P55 — `intro.rs`
`draw_widget` la posait déjà, mais **sous** la bulle de texte, hors du regard.
`Dialogue::draw_quest_arrow` la repose au-dessus de la bulle de quête
(`quest_rect`, `0073cb08`) : pointe au centre du bord haut, écart
`QUEST_ARROW_GAP = 0` mesuré sur la capture.

## 4. Sondes
`eprintln!` de `focus_story_actor` (village.rs), reste d'une sonde U042, retiré.

## 5. Tests
`walkers::tests::a_held_walker_keeps_its_position_and_direction` (position et
direction inchangées sous `update_holding`). `cargo test --locked -p reborn-app` :
153 passés, 0 échec, 2 ignorés.
