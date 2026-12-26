# 30 — Interface 1:1 : écrans, positions, transitions, sons

Analyse du 26 décembre 2026 (tâche I1). Sources : `libiceage.so` (copie privée
du projet Ghidra `~/tmp/ghidra_proj_i1`, lecture seule, base d'image
`0x100000`), tables `21_0xx` et `.LANG` du cache local `~/iav-cache` (lecture
seule), captures `~/apks/iav_screen*.png`.

Adresses : **adresse Ghidra = vaddr ELF + 0x100000**. Les adresses ELF sont
données avec la mention « ELF ». Niveau de confiance indiqué par ligne
(élevé = lecture/décompilation directe ou table vérifiée ; moyen = capture
ou nom explicite ; bas = inférence).

## 1. Synthèse

- Les écrans sont pilotés par un **gestionnaire de panneaux à identifiants
  numériques** : `FUN_004bcc38` (Ghidra `0x4bcc38`) ouvre/ferme un panneau
  `id` avec un tableau de panneaux actifs à `+0x238` et des drapeaux de
  visibilité à `+0x17a0+id` / `+0x1814+id`. Confiance élevée sur le mécanisme.
- Le **bouton retour** est `FUN_0049e844` : il ferme une pile fixe de panneaux
  et joue `sfx_ui_back`, ou `sfx_ui_denied` si un panneau bloquant est encore
  ouvert. Confiance élevée.
- Les textes d'écran sont des **clés `.LANG`** (`22.pak_000..015.bin`,
  13 784 entrées, 16 langues). Les identifiants d'écran numériques ne sont
  pas associés 1:1 aux préfixes de clés dans les données : le lien est fait
  dans le code UI.
- Les **positions/tailles exactes du code** ne sont pas décompilables :
  Ghidra n'a pas découpé le code UI. Voir §2 (limite majeure). Les seules
  mesures fiables sont celles de la capture HUD (§5) et les tailles d'atlas.
- Aucune table `21_0xx` ne contient de mise en page d'écran. `21_026` est un
  ensemble de lignes d'aide (clés `MainHelp_*` et noms d'éléments), pas une
  table de positions (§6).

## 2. Limite majeure : bloc UI fusionné par Ghidra

Toutes les xréfs UI pertinentes (`MainCollectButton` à Ghidra `0x1660973` →
`0x599260` ; `Quest_AcceptBTN` → `0x5670e4` ; `MessageCollection_Title` →
`0x574c08` ; `MessageHUD_Tools_Shop` → `0x599260`, `0x5a4ba8`, `0x5b9ea4`)
tombent dans **une seule FDE `.eh_frame`** :

- FDE unique : `pc=0x45e820..0x4de9fc` (ELF), soit **Ghidra
  `0x55e820..0x5de9fc`**, taille 524 764 octets.
- Vérification : `readelf -wf libiceage.so` et `llvm-objdump -d`.
  `ListFns` ne montre aucune fonction entre `0x55dc9c` et `0x5df594`.
- `Info.java` renvoie `fn=null` pour ces adresses ; `NearFn.java` ne termine
  pas (décompilation d'un bloc de 0,5 Mo).

Le projet étant ouvert en `-readOnly`, aucune fonction ne peut être créée et
ce bloc ne peut pas être décompilé par Ghidra. Conséquence : les coordonnées,
durées d'animation et enchaînements internes des écrans restent à extraire
par désassemblage ciblé ou dans une copie de projet où l'analyse peut créer
ces fonctions. Les faits ci-dessous sont limités à ce qui est lisible :
petites fonctions hors bloc, chaînes, tables et désassemblage ponctuel.

## 3. Gestionnaire d'écrans et transitions

### 3.1 Ouverture/fermeture (`FUN_004bcc38`, Ghidra `0x4bcc38`)

- Entrée : `panel_id` (`param_2`, entier) ; état UI à `+0x17a0[id]`
  (visible) et `+0x1814[id]`.
- Fermeture : retire `id` du tableau d'actifs `+0x238`–`+0x240` (entiers
  u32), marque `+0x1814[dernier_id] = 1`, remet six compteurs à zéro
  (`+0x11f80..+0x11f98`) et un drapeau `+0x12039 = 0`. Confiance élevée.
- Sons joués lors de la fermeture (Ghidra `0x4bcc38`, appels
  `FUN_00741ed0` vers `FUN_00f9946c`) :
  - `sfx_ui_back` pour les IDs `6`, `7`, `0x2f`, `0x56`, `0x67`, `0x6d`,
    `0x4e` et au cas par défaut `0x55` ;
  - `sfx_ui_snap` pour l'ID `0x55` si le panneau `0x6d` est ouvert.
- Musique : les IDs `0xc` et `0x12` déclenchent `m_title` (durée 300)
  via `FUN_00741c44` (`0x4bcc38`, branche `case 0xc/0x12`). Confiance
  élevée sur l'appel, moyenne sur le rôle exact (retour au menu/titre).
- L'ID `0x12`/`0xc` fait aussi `FUN_00641ec0` et `FUN_007f2360` (nettoyage
  d'état UI). ID `0x59` (89) affiche le clavier virtuel
  (`VirtualKeyboard::HideKeyboard` sur la fermeture, `0x4bcc38`).

### 3.2 Bouton retour (`FUN_0049e844`, Ghidra `0x49e844`)

- Teste les panneaux ouverts `6` (menu/pause), `7`, `0x2f` via
  `FUN_006f7e3c(ui, 0, id, 0)`.
- Si un panneau bloquant est ouvert : joue `sfx_ui_denied` et s'arrête.
- Sinon : joue `sfx_ui_back` puis ferme dans l'ordre les panneaux `6`,
  `0x6d`, `7`, `0x2f`, `0x67`, `0x55`, `0x56` par `FUN_004bcc38(id, 0)`.
- Confiance élevée sur le code. Correspondance exacte ID ↔ nom d'écran :
  non établie (limite §2).

### 3.3 Sons d'ouverture/fermeture de popups

- `FUN_00533460` (Ghidra `0x533460`) joue `sfx_character_popup` (popup de
  personnage/dialogue) ; même son dans `FUN_005e0850` (`0x5e0850`).
- `sfx_ui_open` : 35 xréfs dans 23 fonctions (Ghidra `0x4da2e0`, `0x53a674`,
  `0x49e3a4`, `0x493fcc`, `0x4d1da8`, `0x530e3c`, `0x4d0708`, `0x4d07d0`,
  `0x6371e8`, `0x636e78`, `0x7d5920`, `0x4d5518`, `0x5540c4`, `0x4945ec`,
  `0x4cbd70`, `0x4cbdd8`, `0x6c89b0`, `0x4cce64`, `0x4cc4b8`, `0x4e22e0`,
  `0x5e0850`, `0x4e0efc`). `sfx_ui_close` : 28 fonctions (dont `0x53a504`,
  `0x4cbdd8`, `0x4d1708`, `0x4e1540`, `0x5e1540`…). Liste complète
  reconstituable par `FindStr.java` sur la chaîne.
- `sfx_ui_select` (146 appels), `sfx_ui_confirm` (82), `sfx_ui_denied`
  (123) sont les sons génériques de boutons/listes ; `sfx_ui_denied` est
  aussi le son d'action refusée (fonds insuffisants, prérequis).
  Confiance élevée sur l'existence des appels, moyenne sur chaque contexte
  individuel (bloc UI non décompilé).

## 4. Écrans et clés `.LANG`

Source `.LANG` : `~/iav-cache/lang/22.pak_000.bin` (EN) et
`22.pak_001.bin` (FR), format big-endian `u16 len + clés + u16 len + texte +
u32 section` (parseur `tools/lang_extract.py`). Numéros « section » =
index du champ `u32` de l'entrée. Confiance élevée (fichier lu).

| Écran | Clés `.LANG` (famille, nb) | Exemples (section) | Tables associées | Sons déclencheurs (suspectés si « moyen ») |
|---|---|---|---|---|
| Menu principal / pause | `Main*` (540) | `MainResume` (9), `MainHelp` (10), `MainOptions` (11), `MainLanguage` (12), `MainAbout` (13), `MainSettings` (16), `MainSounds` (17), `MainNotifications` (18), `MainConnect` (19), `MainIGM` (28), `MainReset` (29), `MainContinue` (44), `MainQuit` (48) | aucune table de layout ; `21_021` crédits ; `21_020` publicités | `sfx_ui_open`, `sfx_ui_close`, `sfx_ui_back`, `sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_denied` ; `m_title` (retour titre `case 0xc/0x12`, §3.1) |
| HUD village | `MessageHUD_*` (12) | `MessageHUD_Quest` = GOALS (291), `MessageHUD_Tools` = STUFF (292), `_Tools_Shop` (293), `_Tools_Social` (294), `_Tools_Collection` (295), `_Tools_Menu` (296), `_Tools_Breeding` (298), `_Tools_Customize` (299), `_Name` (290), notifications (190–191) | `21_001` (éléments), `21_002` (boutique), `21_004` (quêtes), `21_013` (PNJ) | `sfx_character_popup` (`FUN_00533460`), `sfx_ui_quest_new/update/complete` (`FUN_005e0850`, `0x4dcfd0`), `sfx_achievement` (`0x59a310`) ; `sfx_ui_select` sur les entités |
| Boutique / Stuff | `Mainstore_category_*` (9) | décoration (0), spécial (1), nouveautés (2), animaux (3), attractions (4), amis (5), habitats (6), holiday/soccer (7), VIP (8) | `21_002` (621 entrées : prix, catégorie, id ; `FUN_006681ac`), `21_001` (768 éléments), `21_003` (décorations/bâtiments), `21_019` (devises), `21_009` | `sfx_ia_shop_info_button` (`FUN_004dbb44`, `FUN_004db668`), `sfx_shop_object_locked` (`FUN_004d1da8`, `FUN_004e2bd0`), `sfx_shop_object_buy` (`0x488d40`), `sfx_ui_buy` (31 sites, dont `FUN_004d5a1c`, `FUN_004cb6f8`, `FUN_005e0850`), `sfx_ui_sell` (`FUN_006f1a90`), `sfx_ui_denied`, `sfx_put_away` (`0x4de860`) |
| Quêtes / Objectifs | `Quest_*` + `Quest2_*` + `Quest3_*` + `QuestTaskTracking_*` (~9 033) | `Quest_Reward` (0), `Quest_AcceptBTN` (1), `Quest_GoToBTN` (2), `Quest_SkipBTN` (3), `Quest_TaskCompleted`, titres/intro/hint/tâches par quête | `21_004` (quêtes, 1 518 enregistrements ; `research/12-quests.md`, `23-quest-rewards.md`), sauvegarde `IceAgeQuestStatuses` | `sfx_ui_quest_new` (`FUN_0048d62c` `0x48d62c` + `0x4911c8`), `sfx_ui_quest_update` (`FUN_0049d4c8`, `FUN_0048d62c`, `FUN_006c70fc`), `sfx_ui_quest_complete` (`FUN_005e0850` `0x5e2150`), `sfx_character_popup` |
| Nurserie | `MessageBreedingMenu_*` (29) | `_Title` = NURSERY (215), `_Desc` (216), `_Info1`/`_Info2` (217–218), `_Button_Breed` (219), `_Button_Unlock` (220), `_Button_Place` (221), `_Instant` (222), `_EggHatching_Success`, `_Full`, `_GotSick2` | `21_001` (entités/animaux), sauvegarde `IceAgeBreeding` (`research/21`, `22`) | `sfx_egg_hatched_success` (`FUN_0048d62c`, `FUN_00680cdc`), `sfx_ui_breeding_complete` (`FUN_0048d62c`, `FUN_0071d530`, `FUN_0066f1c8`), `sfx_ui_animal_place` (`FUN_00709fec`), `sfx_ui_animal_heal` (`FUN_00674e28`), `sfx_ui_animal_abandon` (`FUN_0051ac24`), `sfx_ui_animal_sick` (`FUN_0066f1c8`), `sfx_ui_family_complete`, `sfx_ui_denied` |
| Collections | `MessageCollection_*` (7), `Collection_*` (80) | `MessageCollection_Title` = COLLECTIONS (249), `_Complete_Title` (250), `_Desc` (251), `_Reward` (252), `_Button_OK` (253), `_Button_Share` (254), `MessageCollectionItemLocked` (633) ; `Collection_Collect_01_Name`…`_Desc` (0…63) | `21_012` (32 collections : nom, description, 4 animaux, palier, récompense, bonus, id), `21_005` (37 succès), sauvegardes `IceAgeCollections`, `IceAgeNewAchievements` (`research/14`) | `sfx_ui_collection_complete` (`FUN_0048d62c`, `0x48fea8`), `sfx_ui_star_collected` (`FUN_006d8e7c`, `FUN_007207f4`), `sfx_ui_coin_collected`, `sfx_achievement` (`0x59a310`), `sfx_ui_family_complete` |
| Succès | `Achievement_*` (75) | `Achievement_Popup_Complete` (0), `Achievement_Title_Achievement1`… (1…) | `21_005`, `21_007`/`21_008`, `IceAgeNewAchievements` | `sfx_achievement`, `sfx_ui_star_collected` |
| Quêtes guidées / tutoriels | `TutorialsTutorial*` (54+) | `TutorialsTutorial_1_Habitat_Shop`, `TutorialsTutorial_General_HUD_Eye`, `..._Shop_Category_Business/Decoration/Social` | `21_018` (mini-jeux/social), `21_016`/`21_017` (événements) | `sfx_character_popup`, `sfx_ui_select`, `sfx_ui_open` |
| Aide | `MainHelp_*` (82) | `MainHelp_Category_GeneralInterface`, `..._WorldMap`, `..._InGamePurchase`, sections Gameplay (Habitats, Breeding, Collections, Quests, Scarcity…) | `21_026` (576 lignes, voir §6) | `sfx_ui_open`, `sfx_ui_back`, `sfx_ui_close` |
| Achats IAP | `MessageIAP_*` (46) | `MessageIAP_Popup_Buying/Cancelled/Complete/ConnectionFailed*`, `MessageIAP_Main_Button_GoToCoin/GoToCash/FreeCash` | `21_023`/`21_025` (VIP), `21_019` (devises) | `sfx_ui_confirm`, `sfx_ui_denied`, `sfx_ui_buy` |
| Bonus quotidien / événements | `MessageDaily*` (29), `MainComm*` (100+), `MainLiveOps*` | `MessageDailyBonusRestoreMessage1`, `MessageDailyChallenge_Play`, `MainCommunityEvent_*` | `21_014`, `21_016`, `21_017`, sauvegarde `IceAgeDailyBonus` | `sfx_ui_daily_bonus` (`FUN_0048d62c`, `FUN_00679b48`), `sfx_ui_commevent_win` (`FUN_007dc548`) |
| VIP | `VIP_*` (52) | `VIP_Title_*`, `VIP_BuyAcornsIncreaseLevel`, `VIP_MemberLevel`, paliers Cuivre/Bronze/Argent/Or/Platine | `21_022` (niveaux VIP), `21_024` (avantages), `21_023` (récompenses) | `sfx_ui_gold_vip_cue`, `sfx_ui_open` |
| Crédits / contact | `MainCredits_*`, `Contact_*` | `MainCredits_Title`, `Contact_Contact_Menu_Title/Address/Email` | `21_021` (crédits, 330 chaînes), `21_027` (contacts par pays, 74 chaînes) | `sfx_ui_open`, `sfx_ui_back` |
| Chargement | `MainMiscLoading` (37), `MainMiscTapToCont` (38), `MainDownload` (46), `MainRetry` (47), `MainContinue` (44) | `MainMiscLoading` = Now Loading…, `MessageLoadingScreenHint` | aucune | musique/titre (`m_title`), `sfx_ui_confirm` |
| Gestion village (statut, nom) | `MessageVillageStatus_*` (35), `MessageVillageName_*` (9) | `MessageVillageStatus_Title` (255), catégories Animal/Safety/FunBuilding/Size/Reputation/Decoration (256–261) | `21_012` (collections), `IceAgeVillage`/`IceAgeMap` | `sfx_ui_open`, `sfx_ui_confirm`, `sfx_ui_close` |
| Mini-jeux / Dino World | `Minigame_*` (74), `Lottery_*` (34) | `Minigame_KungFuScrat_HUD_Score/Time/Combo`, `Lottery_TreasureHunt_Info_Title` | `21_018` (KUNG_FU_SCRAT, SID_DIVING_MINIGAME, DINO_WORLD…), `21_020` | `sfx_ui_daily_bonus`, sons `MC`/`UI` (`sfx_scrat_*`, `sfx_lottery_*`) |

Notes :

- Les libellés courts ci-dessus (GOALS, STUFF, NURSERY, COLLECTIONS…) sont
  des exemples de clés ; la source complète reste `22.pak_000.bin` hors dépôt.
- Les familles `Quest_*` incluent les variantes `Quest2_*`, `Quest3_*`
  (quêtes saisonnières/DLC) et `QuestTaskTracking_*` (libellés de suivi
  affichés dans le HUD/sidebar). Confiance élevée sur l'existence des clés,
  moyenne sur l'affichage exact par écran.
- `Main*` regroupe aussi des clés de réseaux sociaux, publicités et
  événements (`MainComm*`, `MainLiveOps*`) qui ne sont pas toutes des écrans.

## 5. Positions et tailles mesurées (capture HUD)

Capture `~/apks/iav_screen.png` : 938 × 522 px, RGBA (résolution de capture
émulateur, pas nécessairement la résolution de design du jeu). Mesures par
seuils de couleurs sur les pixels (`zlib` + lecture PNG), boîtes englobantes
`x0,y0–x1,y1`, précision ±2 px. Confiance : **moyenne (capture)**.

| Élément | Boîte (px) | État |
|---|---|---|
| Barre supérieure bleue (nom + VIP + coffres) | `83,0–777,44` | inclut les pastilles bleues |
| Pastille VIP violette | `282,7–400,37` | bord violet seul |
| Badge de niveau (pastille bleue « 2 ») | `65,439–96,469` | coin bas-gauche |
| Bouton GOALS (hexagone orange) | `14,442–83,511` | coin bas-gauche |
| Bouton STUFF (hexagone bleu) | `854,458–923,508` | coin bas-droit (icône) |
| Bulle orange « quête/collecte » n°1 | `391,75–450,146` | au-dessus de l'habitat |
| Bulle orange n°2 | `583,183–642,253` | à droite |
| Bulle bleue (pièce) n°1 | `438,192–476,229` | au-dessus de l'habitat |
| Bulle bleue n°2 | `516,147–554,185` | au-dessus de l'habitat |

Autres observations de capture (confiance moyenne) :

- HUD minimal : coin haut gauche (niveau + pseudo), centre haut (VIP,
  avatar, pièces, glands), coin haut droit (bouton réseau/social orange),
  coin bas gauche (GOALS + badge de notification), coin bas droit (STUFF).
- Les bulles de collecte (orange = animal/bâtiment à collecter, bleu =
  pièce/gland) flottent au-dessus des entités et suivent la projection
  isométrique du village ; elles ne font pas partie de la barre fixe.
- Les largeurs de texte HUD (pseudo, compteurs, GOALS/STUFF) sont d'environ
  12–14 px de hauteur visible sur la capture 938 × 522 ; tailles exactes en
  pixels natifs à confirmer sur capture pleine résolution.

## 6. Tables `21_0xx` liées à l'interface

- `21_026` (31 592 o, 576 lignes) : lignes d'aide. Chaque ligne associe une
  clé (ex. `MainHelp_Resources_Cash_Title`, `env_mushroom2`,
  `fun_up17fanstand_acorn`) à un petit groupe (valeurs 2..5 répétées par
  clé) et des champs numériques (ex. `1, 25, 0.1, 24, 0, 139` pour la
  première ligne). Utilisée par `FUN_007ba018` (Ghidra `0x7ba018`, xréf de
  `MainHelp_Resources_Cash_Title` à `0x7ba4c8`). Confiance élevée sur le
  contenu clé/valeurs et l'appelant, basse sur la sémantique des champs ;
  **ce n'est pas une table de positions d'écran**.
- `21_012` (32 collections) : noms/descriptions (`Collection_Collect_XX_*`),
  4 animaux, palier, récompense, bonus, id (schéma `research/14`). Confiance
  élevée.
- `21_005` (37 succès) : nom, clé titre, clé description, référence, 6 u32.
  Confiance élevée.
- `21_002` (621 entrées) : métadonnées boutique (tag, nom, prix, flags,
  catégorie, id, champs annexes ; parseur `FUN_006681ac`,
  `research/24`). Confiance élevée.
- `21_001` (768 éléments) : noms logiques, clés `ElementName_*`, sons
  `sfx_*`, ids sprite/animation (`research/10`, `08-tables.md`). Confiance
  élevée.
- `21_004` (1 518 quêtes) : libellés de tâches et suivi (`Quest_*`,
  `research/12`, `23`). Confiance élevée sur l'existence, moyenne sur la
  sémantique de tous les `kind`.
- `21_013` (9 PNJ) : clés de messages et villages `.data` ; `21_021` crédits ;
  `21_027` contacts ; `21_022`–`21_025` VIP ; `21_014`/`21_016`/`21_017`
  événements ; `21_018` mini-jeux/social ; `21_019` devises. Confiance
  élevée sur les chaînes, basse sur les champs numériques non décodés.
- `21_007`, `21_008` : 8 octets nuls déchiffrés (aucune donnée d'interface).
- `21_010` : liste noire de mots (filtre de chat), hors interface.

## 7. Sons UI — déclencheurs et xréfs

Source : `~/iav-cache/audio/manifest.tsv` (banque `UI`, 67 sons) et
`FindStr.java` sur `libiceage.so` (46 chaînes `sfx_*` UI trouvées dans le
binaire). Confiance élevée sur les xréfs ; le déclencheur précis est
l'interprétation du nom + de la fonction appelante (moyenne quand le bloc UI
n'est pas décompilé).

| Son | Déclencheur (probable) | Xréf / fonction Ghidra (exemples) |
|---|---|---|
| `sfx_ui_open` | ouverture d'écran/panneau | 35 xréfs / 23 fonctions, ex. `0x4da2e0`, `0x53a674`, `0x49e3a4`, `0x4d5518`, `0x5e0850` |
| `sfx_ui_close` | fermeture d'écran/panneau | 28 fonctions, ex. `0x53a504`, `0x49ea08`, `0x4cbdd8`, `0x4e1540`, `0x5e1540` |
| `sfx_ui_back` | bouton retour / fermeture de panneau | `FUN_0049e844`, `FUN_004bcc38`, `FUN_0049cca0`, `FUN_004cb8b8`, `FUN_004ca7b4` |
| `sfx_ui_snap` | fermeture panneau `0x55` avec `0x6d` ouvert ; alignement placement | `FUN_004bcc38`, `0x55b91c` |
| `sfx_ui_select` | sélection liste/entité | 146 sites, ex. `FUN_0049c398`, `FUN_004d1da8`, `FUN_005f8104` |
| `sfx_ui_confirm` | validation | 82 sites, ex. `FUN_0049d10c`, `FUN_0049ca2c`, `FUN_004d1da8` |
| `sfx_ui_denied` | action refusée / retour bloqué | 123 sites, ex. `FUN_0049e844`, `FUN_0053a504`, `FUN_004d1da8` |
| `sfx_ui_buy` | achat confirmé | 31 sites, ex. `FUN_004d5a1c`, `FUN_004cb6f8`, `FUN_004e2bd0`, `FUN_005e0850` |
| `sfx_shop_object_buy` | achat d'objet boutique | `0x488d40` |
| `sfx_shop_object_locked` | objet boutique verrouillé | `FUN_004d1da8`, `FUN_004e2bd0`, `FUN_0088d7ac` |
| `sfx_ia_shop_info_button` | bouton info boutique | `FUN_004dbb44`, `FUN_004db668` |
| `sfx_ui_sell` | vente/retrait | `FUN_006f1a90` |
| `sfx_put_away` | rangement d'objet | `0x4de860` |
| `sfx_ui_quest_new` | nouvelle quête | `FUN_0048d62c` (`0x4911c8`) |
| `sfx_ui_quest_update` | mise à jour de quête | `FUN_0049d4c8`, `FUN_0048d62c`, `FUN_006c70fc` |
| `sfx_ui_quest_complete` | quête terminée | `FUN_005e0850` (`0x5e2150`) |
| `sfx_character_popup` | popup de dialogue/PNJ | `FUN_00533460`, `FUN_005e0850` |
| `sfx_ui_level_up` | passage de niveau | `FUN_00526f88`, `FUN_007f695c` |
| `sfx_ui_collection_complete` | collection terminée | `FUN_0048d62c` (`0x48fea8`) |
| `sfx_ui_star_collected` | étoile/objectif réclamé | `FUN_006d8e7c`, `FUN_007207f4`, `FUN_00719300` |
| `sfx_ui_coin_collected` | pièce collectée | `FUN_006d8e7c`, `FUN_004ca88c`, `FUN_007207f4`, `FUN_0048d62c` |
| `sfx_ui_click_coin` / `_click_food` | clic sur compteur pièces / nourriture | `FUN_006e44b8`, `FUN_00710988` |
| `sfx_ui_daily_bonus` | bonus quotidien | `FUN_0048d62c`, `FUN_00679b48` |
| `sfx_achievement` | succès obtenu | `0x59a310` |
| `sfx_ui_commevent_win` | événement communautaire gagné | `FUN_007dc548` |
| `sfx_ui_gold_vip_cue` | achat/cue VIP or | chaîne présente dans le binaire ; xréf non collectée (hors lot FindStr) |
| `sfx_ui_breeding_complete` | naissance terminée | `FUN_0048d62c`, `FUN_0071d530`, `FUN_00709fec`, `FUN_0066f1c8` |
| `sfx_egg_hatched_success` | éclosion réussie | `FUN_0048d62c`, `FUN_00680cdc`, `FUN_00718d70` |
| `sfx_ui_animal_place` | placement d'animal | `FUN_00709fec` |
| `sfx_ui_animal_heal` | soin d'animal | `FUN_00674e28` |
| `sfx_ui_animal_abandon` | abandon d'animal | `FUN_0051ac24` |
| `sfx_ui_animal_sick` | animal malade | `FUN_0066f1c8` |
| `sfx_ui_family_complete` | famille complète (nurserie) | `FUN_0048d62c`, `FUN_005e0850` |
| `sfx_ui_expand` | déplier un panneau | `FUN_004954b4`, `FUN_004cfbf8` |
| `sfx_ui_retract` | replier un panneau | `FUN_004954b4`, `FUN_004cfbf8`, `FUN_004e62dc`, `FUN_0051178c`, `FUN_005e0850` |
| `sfx_ui_jumpout_item` | apparition d'objet (roulette/récompense) | `FUN_0070df88`, `FUN_00710a04` |
| `sfx_ui_place_building` | placement de bâtiment | `FUN_004dcfd0` (+ `0x4dc9d4` hors fonction définie) |
| `sfx_ui_snow_clear_01..03`, `sfx_ui_foliage_clear_01..03` | dégagement neige/feuillage | chaînes présentes dans le binaire ; xréfs non collectées (hors lot FindStr) |
| `sfx_swipe_bonus` | bonus de balayage (Collect Frenzy) | `0x6e2a88` (`FUN_006e2a88` non défini) |
| `sfx_companion_found` | compagnon trouvé | `FUN_00709fec` |
| `m_title` | musique du menu principal/titre | `FUN_004bcc38` (`case 0xc/0x12`, `FUN_00741c44` durée 300) |

Bilan de la recherche : 39 chaînes `sfx_*` UI ont été passées à
`FindStr.java` et toutes ont au moins un xréf. Le manifeste `UI` contient
67 entrées ; 7 libellés n'apparaissent pas dans les chaînes du binaire
(`sfx_lottery_wheel_loop`, `sfx_lottery_wheel_slows_down`, `sfx_shake_1` à
`4`, `sfx_xmas_currency_collect`), donc non localisables par cette méthode.
Les autres libellés `UI` du manifeste (ex. `sfx_ui_gold_vip_cue`,
`sfx_ui_snow_clear_*`, `sfx_ui_foliage_clear_*`, `sfx_buck_expand`,
`sfx_countdown`, `sfx_bbl_*`, `sfx_dive_*`) sont présents dans les chaînes
du binaire mais n'ont pas été recherchés par `FindStr` dans ce lot ; voir
`manifest.tsv` pour la liste complète.

## 8. Compléments polices

`research/09-fonts.md` n'est pas modifié (chemin partagé bloqué par le hook
de remise) ; le complément est consigné ici. Source : `~/iav-cache/index.json`
(lecture seule). Dimensions en-tête BSPRITE, confiance élevée ; rôle « taille
de police » : hypothèse haute/moyenne.

| Blob | Taille atlas | Modules | Frames | Anims | Note |
|---|---|---|---|---|---|
| `1_000` | 1023×110 | 238 | 312 | 0 | latin/cyrillique base |
| `1_001` | 1024×105 | 238 | 312 | 0 | variante |
| `1_002` | 1024×162 | 238 | 312 | 0 | variante |
| `1_003` | 1024×242 | 238 | 312 | 0 | variante (haute) |
| `1_004` | 1×1 | 1 | 1 | 1 | placeholder |
| `1_005` | 1024×83 | 238 | 312 | 0 | variante (basse) |
| `1_006` | 1024×113 | 238 | 312 | 0 | variante |
| `1_009` | 170×143 | 236 | 312 | 0 | petite variante |
| `3_000` | 2048×384 | 1225 | 1226 | 0 | coréen |
| `3_002` | 2048×602 | 1189 | 1190 | 0 | coréen |
| `3_003` | 2048×1222 | 1184 | 1185 | 0 | coréen |
| `3_007` | 2048×174 | 1222 | 1223 | 0 | coréen |
| `5.pak_000` | 2048×992 | 2607 | 2608 | 0 | japonais |
| `5.pak_002` | 2048×1234 | 2503 | 2504 | 0 | japonais |
| `5.pak_003` | 2048×1992 | 2485 | 2486 | 0 | japonais |
| `5.pak_007` | 1024×830 | 2607 | 2608 | 0 | japonais |
| `7.pak_000` | 2048×884 | 2605 | 2606 | 0 | chinois simplifié |
| `7.pak_002` | 2048×1274 | 2606 | 2607 | 0 | chinois simplifié |
| `7.pak_003` | 2048×1488 | 1612 | 1613 | 0 | chinois simplifié |
| `7.pak_007` | 2048×410 | 2605 | 2606 | 0 | chinois simplifié |
| `9.pak_000` | 2048×1016 | 2653 | 2654 | 0 | chinois traditionnel |
| `9.pak_002` | 2048×1260 | 2548 | 2549 | 0 | chinois traditionnel |
| `9.pak_003` | 2048×2022 | 2527 | 2528 | 0 | chinois traditionnel |
| `9.pak_007` | 1024×848 | 2653 | 2654 | 0 | chinois traditionnel |
| `11_000` | 2047×58 | 289 | 290 | 0 | kana/symboles |
| `11_002` | 2046×72 | 287 | 288 | 0 | variante |
| `11_003` | 2048×104 | 286 | 287 | 0 | variante |
| `13_003` | 2047×96 | 162 | 163 | 0 | thaï |

Couverture `glyph-map.json` : `1_000` 161/312 mappés, `3_000` 1224/1226,
`5.pak_000` 2507/2608, `7.pak_000` 2532/2606, `9.pak_000` 2616/2654,
`11_000` 283/290, `13_000` 163/165.

Le HUD de la capture utilise le petit atlas latin (texte 12–14 px visibles).
Aucune preuve dans le binaire d'un usage de `roboto_medium_numbers.ttf`.

## 9. Limites et prochaines actions

1. **Décompiler le bloc UI** `0x45e820..0x4de9fc` (ELF) :
   soit dans une copie du projet Ghidra où l'analyse peut créer les fonctions
   (exiger une autorisation de non-`readOnly` sur une copie privée), soit en
   découpant par les tables `.eh_frame`/appels et en désassemblant chaque
   état du `switch` géant.
2. Associer chaque **ID de panneau** (`6`, `7`, `0x2f`, `0x55`, `0x56`,
   `0x67`, `0x6d`, `0x4e`, `0x57`…) à un nom d'écran (menu, boutique,
   quêtes, nurserie, collections, options) en suivant les tables de saut et
   les clés `.LANG` appelées dans chaque branche.
3. Extraire les **coordonnées natives** (design resolution, ancrages,
   tailles) depuis le bloc UI ; les mesures §5 restent des mesures de capture
   et ne remplacent pas les constantes du jeu.
4. Chronométrer les transitions (durées de fondu/glissement) par captures
   vidéo Android ; aucun timing n'a été lu dans le binaire.
5. Confirmer les sons sans xréf par recherche dans les appels indirects
   (`FUN_00741ed0` avec chaîne construite) ou par captures.

## 10. Notes d'intégration app (tâche Q2, 26 décembre 2026)

- `crates/reborn-app/src/main.rs` utilise les clés `.LANG` de §4 pour les
  libellés HUD et panneaux : `SNS_Game_Title`, `MainContinue`,
  `MessageHUD_Quest`, `MessageHUD_Tools_Shop`, `MessageCollection_Title`,
  `MainHelp_Resources_Coins_Title`, `MainHelp_Resources_Cash_Title` (repli
  anglais si clé/cache absent). Confiance élevée sur les clés (valeurs FR/EN
  relues dans `22.pak_001.bin`/`22.pak_000.bin`).
- Les IDs de panneaux `0x0c`/`0x12` (§3.1, `m_title`) sont portés par la
  constante `MAIN_MENU_PANELS` de `main.rs` et journalisés à la sortie du menu
  titre. Les autres IDs de la pile retour (`6`, `0x6d`, `7`, `0x2f`, `0x67`,
  `0x55`, `0x56`, `0x59`) restent non utilisés tant que la correspondance
  ID ↔ écran (§9 point 2) n'est pas établie.
- Aucune table de layout n'existe : les positions restent les constantes
  d'écran de `main.rs` (mesures de capture §5, confiance moyenne).

## 11. Notes d'intégration app (tâche D2, 26 décembre 2026)

- **Polices / glyphes** : voir `research/25-glyph-mapping.md` (notes D2).
  `load_ui_font` inverse `fonts/glyph-map.json` pour `1_000` (161 points
  mappés, dont le cyrillique) et conserve le repli ASCII + pliage des
  diacritiques pour les composites non mappés.
- **Repères d'écran (§5)** : `HudLayout` projette les boîtes mesurées sur la
  capture 938×522 vers la fenêtre courante (`sx = w/938`, `sy = h/522`).
  Utilisées pour la hauteur de la barre supérieure (44 px de référence),
  le badge de niveau (`65,439–96,469`), GOALS (`14,442–83,511`) et STUFF
  (`854,458–923,508`). Confiance moyenne (mesures de capture) ; la boîte
  « barre supérieure 83,0–777,44 » est appliquée en pleine largeur avec la
  même hauteur, car la capture ne donne pas les coins exacts hors pastilles.
- **Transitions** : `Fade` (fondu + glissement de 40 px) sur les panneaux
  collections (`O`) et succès (`K`), avec sons `sfx_ui_open` / `sfx_ui_close`
  (§7, confiance moyenne sur le contexte) ; fondu au départ du menu titre
  (IDs `0x0c`/`0x12`, §3.1). Durée `UI_TRANSITION_SECS = 0.22 s` : aucune
  durée n'est lue dans le binaire (§9.4), valeur provisoire, confiance
  basse.
- **Limites** : pas de fondu/glissement sur la boutique et les quêtes ;
  correspondance ID ↔ écran (§9.2) toujours non établie pour la pile retour
  (`6`, `0x6d`, `7`, `0x2f`, `0x67`, `0x55`, `0x56`, `0x59`) ; libellés de
  diagnostic toujours hors `.LANG`.
