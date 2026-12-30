# Relais · `quete-dialogue-sid-5` — relevé des sondes, pas de correctif

## Fait
- Lecture de `AGENTS.md` et de la consigne.
- Sondes U042 repérées : `hud.rs:612` (`point`, sorties anticipées `0x81`..`0x89`) et
  `hud.rs:866` (triplet `retour= offerte= montrée= widget=`).
- Lancement réel du client avec le cache privé (sans `xvfb-run`, absent de la machine ;
  `DISPLAY=:0`) : démarrage, projection de `start.data`, `U038 : aucune offre unique au
  niveau 1.` Le HUD n'est pas dessiné en aperçu marché : aucune ligne `U042 · draw`.
- Analyse de la position du bloc de la réplique dans `draw` (dernier bloc, après
  `level_up_open()` et `self.step == Stage::Market`) et des trois chemins d'armement
  (`second`, `open_quests()` l. 600 et l. 1115, `quest_greeting`).
- Relevé complet dans `research/201-quete-dialogue-sid-5.md`.

## Limite / non fait
- Les deux dernières lignes `U042 · …` demandées par la consigne **n'ont pas pu être
  obtenues** : il faut atteindre le niveau 2 et revenir au village en interactif (ou
  réutiliser le test ignoré `the_sid_greeting_widget_loads_from_the_cache` avec
  `REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh`).
- Aucun code Rust modifié : `./dev check` a été lancé après ce commit (voir la réponse du lot). Les sondes `point`,
  `quest_diag` et les `eprintln!("U042 …")` sont laissées en place, c'est l'instrument du
  relais suivant.

## Suite suggérée
1. Relever le triplet `retour= offerte= montrée= widget=` en jeu (niveau 2 -> village).
2. Corriger la condition qui manque (offre non posée, ou sortie anticipée), avec le test
   déterministe « s'affiche une fois, disparaît au premier clic, n'ouvre pas P24 ».
3. Retirer les sondes, lancer `./dev check`, commiter.
