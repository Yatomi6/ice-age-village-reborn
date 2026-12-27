# C17 — Refonte UI sur captures

Branche `agent/refonte-ui-captures`. Départ sur `14e698f0e984d8bc2a01ff7fe527ed81dc6ab82a`.
Commits locaux réappliqués sur `d29b0b097aa84c508cb8f26526f26417960fedd5`
pour conserver les branchements C15 intégrés entre-temps. Aucun changement de
`ui_tutorial.rs`, du cœur ou des données. Aucune intégration dans main.

## Étapes

1. Inventaire des 28 originaux, inspection en planche, histogrammes et composantes
   connexes. Première série Xvfb sur le client initial. 77 tests client au départ.
2. Kit `ui_reborn.rs`, palette, panneaux, états de boutons, croix et cibles.
   `scene_ui.rs` et `main.rs` partagent les rectangles de survol et de clic.
   La dernière action dessinée prime sur sa fiche. Correction de Tab et de la
   molette pour éviter le changement de visionneuse et le zoom sous un panneau.
3. `ui_shop.rs` réemploie le résolveur du village et cadre les modules de la
   première pose sans charger une deuxième copie des textures. Prix, soldes
   et récompenses restent issus de la session. `ui_nursery.rs` libère le pied,
   `ui_quests.rs` remet les portraits derrière le cadre et `ui_minigames.rs`
   sépare les actions avec prise en charge des retours à la ligne.
4. Pages secondaires, cadre violet VIP et transition de chargement via
   `textures.rs`. Le minuteur démarre à la première image. Le conseil utilise
   `MessageLoadingScreenHint1` et disparaît si la clé manque.
5. Contrôle après C15. Correction de la double projection des textes du HUD
   détectée à 1280 × 720, avec régression automatisée. Mesures et preuves
   détaillées dans [le rapport](../validation/rapport-c17.md).

## Vérifications

- `bash tools/agent.sh env cargo test -p reborn-app --locked` a validé 88 tests.
- `bash tools/agent.sh env ./dev build` et `bash tools/agent.sh env env DISPLAY=:119 ./dev smoke`
  ont réussi avec 120 images en mode synthétique pour le smoke.
- `bash tools/agent.sh env ./dev agent check` lance `bash tools/check.sh`.
  272 tests Rust réussis, deux ignorés et 118 tests Python réussis.
  Build et Clippy terminés avec avertissements, notamment champ authors inutilisé,
  code mort du tutoriel et suggestions de simplification dans le client.
- Rustfmt 2021 vérifié sur les sept modules hors main. Dans main, seuls les
  blocs touchés ont été formatés. Diff relu contre la base et `git diff --check`.
- Xvfb, deux profils isolés et cache local en lecture seule. Inspection des
  captures, contrôle des dimensions et intégrité des PNG dans
  `~/iav-validation/ui-captures/`. Aucun fichier de jeu dans les commits.

## Limites et prochaine vérification

Le rapport distingue les écrans absents et les variantes inaccessibles. Refaire
les parcours avec un profil de test avancé pour les nids occupés, le stock,
les quêtes, les collections complètes et les jeux déverrouillés. Revoir aussi
la première vignette vide et les illustrations schématiques.

La branche C5 `agent/menu-pause` modifie également `main.rs`. Le contrôle par
chemins signale ce partage même si une comparaison à trois voies en lecture
seule avec `git merge-file -p` ne signale aucun conflit textuel sur la version
observée. L’intégrateur doit revoir la priorité des entrées Échap, le menu
et les modales après rapprochement des deux branches.
