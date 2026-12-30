# 201 · Réplique de Sid au retour au village (lot `quete-dialogue-sid-5`)

## Ce qui est établi (journal du 30 décembre, sondes U042)

- Point de départ : `crates/reborn-app/src/loading/hud.rs`, `draw`. La réplique de Sid
  (`quest_greeting_due(returned, armed, shown)`, widget P55 `quest_dialogue`) est évaluée
  **en fin de `draw`** (l. 856-882), après plusieurs sorties anticipées numérotées
  (`point(1)`..`point(9)`), la sortie du panneau 0xb (`level_up_open()`) et la sortie du
  marché (`self.step == Stage::Market`, l. 718).
- Exécution réelle (`./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh`,
  `REBORN_HUD_PREVIEW=market`, `REBORN_P55_LANG=1`) : l'application démarre, charge la
  scène, et journalise `U038 : aucune offre unique au niveau 1.` — au niveau 1 aucune
  quête n'est ouverte, donc `open_quests()` (l. 1149) laisse `quest_def = None` et
  `quest_offer = None`. Le triplet `U042 · réplique de Sid` n'a pas été atteint pendant
  ce lancement (HUD non dessiné en aperçu marché), donc les deux dernières lignes
  `U042 · …` demandées par la consigne restent à relever en jeu interactif.
- Les trois conditions sont armées par trois chemins distincts : `returned` par
  `self.second` (`SecondScreen::shows_lines()` -> `false` après la 7e réplique, l. 856),
  `armed` par `open_quests()` appelé au chargement (l. 600) et à `release_exit` (l. 1115),
  `shown` par `quest_greeting`, remis à vrai dès le premier affichage.
- Le clic de fermeture est déjà en place (l. 1330, `dialogue.advance()`, `return true`)
  et n'ouvre pas P24 : `clicked_panel_phase` n'est atteint qu'après.
- Ouvert : laquelle des trois conditions manque au retour au village après le niveau 2.
  Deux candidats restent que la numérotation des sondes ne distingue pas : la sortie du
  panneau 0xb (`level_up_open()`, l. 843-853) et la sortie du marché
  (`self.step == Stage::Market`, l. 718) — aucune des deux ne porte de code `point()`.
  Les sondes U042 sont conservées intactes pour le relais suivant.
