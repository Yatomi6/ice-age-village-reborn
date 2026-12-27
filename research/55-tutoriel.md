# 55 - Tutoriel de première partie

## Portée et limites

Cette note sépare les faits vérifiables des hypothèses. Le projet Ghidra
`/tmp/ghidra_proj` était absent lors de cette reprise. L'analyse Ghidra
exclusive n'a donc pas pu établir les adresses, fonctions, déclencheurs,
conditions de fin ou format de persistance. Aucune valeur n'est inventée.

## Sauvegarde `IceAgeFirstAction`

- Provenance : nom confirmé dans `research/21-savestates-and-breeding.md`,
  inventaire issu de `libiceage.so` / projet Ghidra.
- Niveau de confiance : élevé sur l'existence du fichier, faible sur sa structure
  interne (aucune structure n'est décodée).
- Les blocs XOR32 généraux existent dans le format Reborn, mais
  `IceAgeFirstAction` n'a pas de parseur ou encodeur dédié.
- Décision C15 : aucun aller-retour n'est ajouté dans `reborn-formats`; cela
  évite de prétendre connaître un format non établi.

## Clés `.LANG` vérifiées

Les clés suivantes ont été confirmées dans les blobs locaux
`~/iav-cache/lang/22.pak_000.bin` et `22.pak_001.bin` avec
`parse_lang`/un script de lecture local. Aucun texte propriétaire n'est copié
dans le dépôt.

### Partie principale

- 54 clés commencent par `TutorialsTutorial_*`.
- Exemples confirmés :
  `TutorialsTutorial_1_Habitat_Intro`,
  `TutorialsTutorial_1_Habitat_Intro_Title`,
  `TutorialsTutorial_1_Habitat_Tools`,
  `TutorialsTutorial_1_Habitat_Shop`,
  `TutorialsTutorial_General_Shop_Category_Business`,
  `TutorialsTutorial_General_Shop_Category_Decoration`,
  `TutorialsTutorial_General_Shop_Category_Social`.
- Ordre d'exécution : **à confirmer** sans Ghidra ni capture du tutoriel.
- Conditions de fin : **à confirmer**.
- Persistance : **à confirmer**; `IceAgeFirstAction` reste non décodé.
- Capture à l'écran : aucune capture du tutoriel dans
  `~/code/perso/ice-age-village-reborn/screenshots/`; **à confirmer**.

### Kung Fu Scrat

Le premier écran est sourcé par les clés suivantes, toutes présentes en cache :

- `Minigame_KungFuScrat_Tuto_Title`
- `Minigame_KungFuScrat_Tuto_Content1`
- `Minigame_KungFuScrat_Tuto_Content2`
- `Minigame_KungFuScrat_Tuto_Content3`
- `Minigame_KungFuScrat_Tuto_Play`
- `Minigame_KungFuScrat_Tuto_Practice`
- `Minigame_KungFuScrat_Tuto_PayAcorn`
- `Minigame_KungFuScrat_Tuto_PayToken`

Mise en page exacte : **à confirmer**. La relation bouton / coût / mode est
documentée sans montant exact dans `research/28-mini-jeux-dino.md`.
Confiance élevée sur les clés; moyenne sur leur mise en page.

### Sid's Egg Rescue

Sept clés sont confirmées:

- `TutorialsUP13_SidDiving_Popup1` à `Popup6`
- `TutorialsUP13_SidDiving_PopupNoToken`

C15 affiche uniquement `Popup1` si cette clé est disponible. Les popups 2 à 6
et leur ordre ne sont pas codés sans preuve Ghidra/layout.

## Comportement Reborn livré

`ui_tutorial.rs` contient un état déterministe avec:

- état actif/completed;
- bornes de l'index d'étape;
- suivant / fermer;
- Entrée, Espace, Flèche droite et Escape;
- clic sur suivant/fermer;
- masque plein écran;
- panneau bleu Reborn avec couleur `#29ACFF`;
- bouton vert `#57B800` et fermeture rouge;
- pas de rejeu après `completed` dans la même session.

La persistance disque n'est pas simulée: le format `IceAgeFirstAction` n'étant
pas établi, cette implémentation ne écrit aucun champ binaire inventé.
