# Relais · `quete-dialogue-sid-8` — le bon dialogue de Sid : clé confirmée, écran à corriger

## Fait
- Relevé des 31 clés `TutorialsTutorial_Quest_*` du cache : **aucune** ne dit
  « clique sur la quête ». La clé du moment est bien
  `TutorialsTutorial_Quest_QuestGiver` ; sa valeur FR/EN est exactement le texte
  de la capture de référence (« Swing by so we can put our brilliant heads
  together… »). Détail : `research/213-quete-dialogue-sid-8.md`.
- Sonde temporaire (`eprintln!` dans `Dialogue::build`, forçage
  `REBORN_HUD_PREVIEW=questgiver`) : le client charge et imprime bien
  `clé=TutorialsTutorial_Quest_QuestGiver`. Capture de notre fenêtre pendant la
  sonde : ce qui s'affiche à l'écran est la **file P55 du niveau 2**
  (`Dialog_NewStoryDialog_1_x` puis `2_x`), pas la réplique — celle-ci est
  dessinée sous le dialogue P55 (`loading.rs` dessine P55 après `hud.draw`).
- Sonde retirée. Test déterministe ajouté :
  `loading::intro::quest_giver_tests::la_replique_de_sid_garde_la_cle_du_widget_de_quete`.

## Limite / non fait
- La **cause réelle de l'écart** reste à trancher : l'ordre exact entre la fin
  de la file P55 et l'apparition de `QuestGiver` (+ bulle + flèche) n'est pas
  sourcé ; le point d'armement actuel (`sid_glide`, armé à `Done` /
  `focus_story_actor(0)`) est une reconstruction. Non vérifié en jeu faute de
  session interactive de niveau 2 dans ce lot.
- Aucune comparaison côte à côte chiffrée (± n px) : la fenêtre de ce bac à
  sable s'ouvre en 475 × 258 (pas de `xvfb-run` ici), la géométrie du panneau
  n'est donc pas remesurée.

## Suite suggérée
1. Écrire la source de l'ordre : adresse qui, à la sortie de la file P55,
  échange le dialogue P55 contre la réplique `QuestGiver` puis pose la bulle de
  quête (`0073cb08`) et la flèche.
2. Essai propriétaire en niveau 2 pour confirmer l'écran visible après achat du
  paresseux.
