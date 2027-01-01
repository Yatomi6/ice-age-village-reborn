# 277 — Dino World : état des sources et portée implémentée

Analyse de la tranche demandée à partir du dump `~/tmp/reborn-exports/all.txt`,
des tables `21_018` / `21_001` / `21_002`, du code Rust courant et des noms de
ressources du cache privé. Aucun contenu extrait n'est ajouté au dépôt.

## Déblocage et déclencheurs

- `21_018` place `DINO_WORLD` au niveau 25 et `DINO_WORLD_UNLOCK` au niveau 35.
  `FUN_00526f88` incrémente `IceAgePlayerVO+0x280`, parcourt les entrées de
  palier (`entry+0x84`) et traite `DINO_WORLD_UNLOCK` par nom, avec un drapeau
  joueur à `+0x350`. `DinoWorldProgress::availability()` conserve la distinction
  : au niveau 25 l'accès anticipé est proposé, au niveau 35 l'accès est gratuit.
  Le prix anticipé n'est pas sourcé dans l'APK et reste fourni par l'appelant.
- `FUN_00620ddc` construit `Dialog_BuckIce_Level%i` avec le niveau courant.
  Lorsque le niveau dépasse `0x18` (24), et que le drapeau lu via
  `FUN_00642ca4` est nul, la fonction construit `Dialog_DinoWorldUnlockPrompt`.
  Son action positive pointe vers `LAB_00525008`, dont le corps d'action n'est
  pas isolé comme fonction dans le dump ; il n'est donc pas réimplémenté.
- `FUN_00534130` contient le message `MessageDino_TooLowLevel` dans un chemin
  d'interaction. Le lien entre ce chemin, chaque élément de `21_001` et le
  déclencheur complet d'entrée n'est pas établi.

## Bascule et sauvegarde

- `FUN_008184a0` construit les choix `MessageToDinoWorld` et
  `MessageToIceWorld`, avec le titre `MainHelp_Gameplay_DinoWorld_Title` et
  l'élément `MainItem_World`. Le callback `FUN_004d0e30` place le résultat 8
  lorsque `UI+0x11fe8` indique la glace, ou 9 lorsqu'il indique Dino World,
  via `FUN_004a5b58`. Cette sélection ne démontre pas, à elle seule, le
  chargement de la carte ni la transition visuelle.
- `FUN_004bb05c` choisit la ressource `IceAgeMap` ou `IceAgeDinoMap` d'après
  `UI+0x11fe8`. `FUN_00531878` sérialise la liste d'objets courante sous
  `_gameMap3` ou `_dinoMap`; `FUN_004b5114` restaure la carte selon le même
  drapeau. `FUN_007abba4` référence aussi `IceAgeDinoMap` et `IceAgeDTData`.
  Cela confirme une carte Dino distincte, mais pas la répartition complète des
  monnaies, XP, quêtes, inventaires, productions et nids entre les profils.
- Le client réutilise encore les parcelles de `IceAgeMap`. Le module de profil
  accepte maintenant explicitement `World::Dino` pour pointer vers
  `IceAgeDinoMap` et lire/écrire ses `land_lock`, sans toucher à la carte glace.
  Ce chemin est testé avec deux profils synthétiques ; il ne constitue pas un
  décodeur de tous les états Dino.

## Catalogue et scène

- `list_a` des tables d'éléments porte les drapeaux de monde : 0 pour la glace,
  1 pour Dino World. `market_catalog_for_world()` et
  `initial_animals_for_world()` filtrent désormais sur le monde demandé. Les
  fonctions historiques continuent d'appeler le filtre glace, sans changement
  de résultat. Un test synthétique vérifie qu'un modèle limité à chaque monde
  n'apparaît pas dans l'autre.
- Le cache privé contient `amz/start_dino.data` (869 placements, 4 parcelles)
  ainsi que des ressources d'atlas `28_*` / `30_*` et des sons d'ambiance Dino.
  Le client charge toujours `amz/start.data` dans `Projection::load`; il ne
  charge ni ne peint la scène Dino. Les associations précises du sol, des
  parallaxes et des fonds à leurs données `28_*` / `30_*` restent ouvertes.
  Aucun placement ni contenu de ces fichiers privés n'est recopié ici.
- Le code client n'expose pas encore le choix de monde de `FUN_008184a0`, les
  dialogues de Buck, les quêtes propres à Dino, ni le retour vers la glace.
  Une capture de Dino World ne peut donc pas être produite honnêtement avec
  l'état actuel ; les captures de travail restent hors dépôt.

## Portée

Livré dans ce lot : filtrage de catalogue par `list_a` et sélection du fichier
de carte pour les parcelles par monde. Les tests de `DinoWorldProgress` couvrent
déjà les états avant 25, au niveau 25 et au niveau 35. La scène, le flux
d'entrée/sortie, le déclenchement exact des quêtes et la sauvegarde complète
restent bloqués par U091–U094 ; aucune interface provisoire n'est présentée
comme le jeu.
