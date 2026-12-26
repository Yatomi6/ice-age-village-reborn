# 28 — Mini-jeux (Kung Fu Scrat, Sid's Egg Rescue) et Dino World

Rétro-ingénierie en lecture seule de `libiceage.so` (projet Ghidra
`/tmp/ghidra_proj_m1`, copie privée de `/tmp/ghidra_proj` ; `analyzeHeadless
-readOnly`, base d'image **0x100000** : `adresse_ghidra = vaddr ELF + 0x100000`,
scripts `tools/ghidra/`). Sources complémentaires : tables `~/iav-cache/tables/`
(`21_018`, `21_019`), `.LANG` anglais `~/iav-cache/lang/22.pak_000.bin`
(clés citées ; le français est dans `22.pak_001.bin`).

Convention de confiance : **élevée** = lue directement dans le code ou la table
avec correspondance vérifiée ; **moyenne** = déduite du code/des clés de
localisation sans test en jeu ; **faible** = hypothèse non vérifiée.

## 1. Vue d'ensemble

| Élément | Type | Déblocage | Table / code | Confiance |
|---|---|---|---|---|
| **Kung Fu Scrat** | mini-jeu (boutique, bâtiment `spe_kungfuscrat`) | niveau **3** (`21_018` ligne `KUNG_FU_SCRAT`) | `21_018`, `FUN_006a3608` | élevée |
| **Sid's Egg Rescue** | mini-jeu (bâtiment `PIRATE_SHIP`, `UP13SidDiving`) | niveau **30** (`21_018` `SID_DIVING_MINIGAME`, clé `Minigame_SidDivingUnlockMessage`) | `21_018`, `.LANG` | élevée |
| **Dino World** | second village (jungle) | niveau **25** (`DINO_WORLD`), puis **35** (`DINO_WORLD_UNLOCK`) | `21_018`, `FUN_00526f88` | élevée (niveaux), moyenne (coût) |
| **Collect Frenzy / SwipeCollect** | mini-jeu d'événement (`COLLECT_FRENZY`) | niveau **15** | `21_018`, clés `Minigame_SwipeCollect_*` | moyenne |
| **Social** | écran social (`SOCIAL`) | niveau **6** | `21_018` | élevée |
| **Hyrax Tree** | arbre à daman (`HYRAX_TREE`) | niveau **20** | `21_018` | élevée |
| **Holiday Kits** | kits saisonniers (`HOLIDAY_KITS`) | niveau **22** | `21_018` | élevée |
| **Habitat Customization** | personnalisation d'habitat (`HABITAT_CUSTOMIZATION`) | niveau **40** | `21_018` | élevée |

Les niveaux ci-dessus sont lus dans la table `21_018` (cf. §5) et recoupés avec
le code de montée de niveau (`FUN_00526f88`) et les textes `.LANG`.

## 2. Kung Fu Scrat

### 2.1 Déclenchement

- Achat du bâtiment de boutique `spe_kungfuscrat` (`ElementName_Spe_KungFuScrat`
  = « Kung Fu Scrat » ; entrée `KungFuScrat1` de `21_003`). Le bâtiment se
  récolte et donne des **tokens** (clé `.LANG`
  `Minigame_KungFuScrat_Tuto_TokenHelp` : « Tokens are used exclusively to play
  mini-games. You can get tokens by collecting the mini-game buildings and
  sometimes by clearing snow piles. »). Confiance **moyenne** (texte + entité
  `spe_kungfuscrat` référencée par `FUN_006a2924`/`FUN_006a2bfc`).
- Entrée dans le jeu : bouton `MessageContextButtonMinigameKungFuScrat`
  (« Play game! ») → `FUN_004deee0` ouvre la session UI
  `KungFuScratMinigame` (`FUN_007b494c`) ; l'objet est ensuite ré-annoncé par
  `FUN_007a4cb4` (section `enter_section`/`exit_section`, ex.
  `KungFuScratVideo`, `exit_section_KungFuScratMinigame`, `KungFuScratResult`).
  Fermeture : `FUN_0049cf14` (état UI `0x30`) et `FUN_0049cff8` (état `0x34`).
  Confiance **élevée** (les deux fonctions comparent la chaîne
  `KungFuScratMinigame`).
- Tutoriel/écran d'accueil : `Minigame_KungFuScrat_Tuto_*` (règles, prix du
  jour, boutons `Play`, `Practice`, `Play for %d \[29]` = **acorns** et
  `Play for %d \[119]` = **tokens**). Le mode `Practice` existe et n'accorde
  aucun gain (`Minigame_KungFuScrat_Reward_Practice` = « No rewards! »).
- Alternative sans monnaie : `Ad_Minigame_WatchAd` / `Ad_Minigame_PlayForFree`
  / `Ad_Minigame_OnlineRequired` (regarder une vidéo pour jouer gratuitement).
  Confiance **moyenne**.

### 2.2 Règles (machine à états `FUN_006a3608`)

Fonction `FUN_006a3608` @ `0x6a3608` : état principal `*(u32*)(this+0xa70)` :

| État | Rôle (déduit du code) |
|---:|---|
| 1 | démarrage / mise à jour des entités, sons d'ambiance, apparition |
| 2 | vagues : spawn de piranhas, collisions, score et combo |
| 3 / 4 | fin de partie (timer écoulé ou échec) : calcul du score, enregistrement du record, soumission du score |
| 6 / 7 | nettoyage + arrêt des boucles musicales, remise à zéro, fin de session |
| 8 | séquence « bonus » temporisée (compte à rebours **6000 ms**, `this+0xb3c`) |

- **But** (`.LANG` `Minigame_KungFuScrat_Tuto_Content1/2/3`,
  `MainHelp_Gameplay_KungFu_Content`) : trancher le maximum de piranhas avant
  la fin du chronomètre, éviter les poissons à pointes, et gagner pièces,
  glands ou un gros lot (« Get rewarded with coins, acorns or a big surprise! »).
- **Chronomètre** : durée initiale lue via le magasin de réglages
  `FUN_004929b8(joueur, 0x2d1)` (`FUN_0064b480/FUN_0064b518` sur `this+0xafc`) ;
  ré-armé par `0x2e4` (`this+0x840`). Décompte par pas de temps `this+0xac4`
  (ms/frame). Confiance **moyenne** (ids de réglages, valeurs non extraites).
- **Piranhas** : apparition `FUN_006a2104` (positionné dans le rectangle de jeu
  à partir de 4 coins ; type de poisson choisi par `FUN_006a25d0` dans 4/3
  tables de 3–4 variantes `DAT_016711bc/e0` etc. ; probabilité paramètre
  `0x2c3`/`0x2c4`, timeline `0x2c7`, boost `0x2cb`, échelle `0x2c8`, vitesse
  `0xa4`/`0xa5`/`0xa6`/`0xa7`, dérive `0x2bd`/`0x2c0`). Confiance **moyenne**.
- **Barème par palier** (`FUN_006a1f38` @ `0x6a1f38`) : palier `L` =
  `this+0xa90`. Trois réglages par palier :
  `0x77 + 3L` (budget de temps / réserve), `0x78 + 3L` (cible de points),
  `0x79 + 3L` (points par unité). Ensuite :
  - `this+0xab4` = `int(0x79+3L)` + bonus temporel
    (`int(0x2bf) * int((t/1000) / 0x2e1))` ;
  - `this+0xaac` = `int(0x78+3L)` + bonus `int(0x2be) * int((t/1000) / 0x2c1))` ;
  - cible totale `this+0xa98` = somme des deux ;
  - intervalle de rappel `this+0xa9c = int(0x77+3L) / cible`.
  Le passage au palier suivant se fait quand la cible est atteinte ; paliers
  0→5 puis tirage aléatoire 5..9 ou 10..14 (`FUN_0072ac14() % 5 + 5` ou
  `% 5 + 10`) selon la durée de partie (`this+0x838 < 0`). Confiance **moyenne**.
- **Combo / bonus** : compteur de combo `this+0xa90`, HUD `.LANG`
  `Minigame_KungFuScrat_HUD_Combo` (`x%d`), `HUD_Hit` (`HIT`), `HUD_Miss`
  (`MISS`), `HUD_Bonus`/`HUD_Bonus_2` (`TRIPLE` / `BONUS`). Le multiplicateur et
  le bonus triple sont pilotés par les réglages ci-dessus. Confiance **moyenne**.
- **Jackpot** : seuil de score `0x2ea` (comparé au score du joueur
  `IceAgePlayerVO+0x4c0 +0x280`) déclenche l'état 8 (6000 ms) puis
  `FUN_005114f4` (confirmation/fermeture de la fenêtre de résultat) ;
  `Minigame_KungFuScrat_Jackpot_*` (`JACKPOT!`, partage réseaux sociaux),
  `SNS_MSG_JackpotReward` (« … jackpot in Kung Fu Scrat … »). Confiance
  **moyenne** (code) / **élevée** (existence du jackpot, `.LANG`).
- **Sons** (références directes dans `FUN_006a3608`, adresses Ghidra des
  chaînes) : `m_minigame_kungfu_fight_intro`, `_loop`, `_win`, `_loose`,
  `sfx_piranha_bite`, `sfx_piranha_appear_01`, `sfx_piranha_falling`,
  `sfx_piranha_falldown`, `sfx_scrat_cryout`, `sfx_gong`,
  `evt_kungFuScrat_warCry`, `evt_kungFuScrat_punch`, `evt_pirana_hit`.
  Confiance **élevée**.
- **Pause** : `Minigame_KungFuScrat_Pause` affiché par `FUN_0053369c`, avec
  confirmation d'achat optionnelle (`MessageCashConfirmCancel/Yes`).
  Confiance **élevée**.
- **Rejouer / continuer** : `Minigame_KungFuScrat_Continue` (« Pay %s %d to
  continue? »), `Minigame_KungFuScrat_Lose_Content` (« … try again for %d\[29]? »
  = acorns), `Minigame_KungFuScrat_Lose_Content_Practice` (retry gratuit en
  mode entraînement). Confiance **élevée** (`.LANG`) / **moyenne** (montants
  exacts : réglés hors APK, cf. §5.4).

### 2.3 Score, record et quêtes

- **Record** : stocké dans `IceAgePlayerVO +0x29c` (`FUN_006a3608` compare le
  score `iVar3` trouvé sur `this+0xafc` à `*(int*)(player+0x4c0)+0x29c`).
  Confiance **élevée** (offset).
- **Soumission du score** : `FUN_0050d26c(joueur, score)` @ `0x50d26c` appelle
  `ClientSNSInterface::postLeaderboardScore(0xc, "CgkI_7jY3vkNEAIQIg", score)`
  → classement `0xc`. Confiance **élevée**.
- **Quêtes** : `FUN_006c6428(cfg, 0x1a, 1, …)` = `TaskKind 26` (« jouer à un
  mini-jeu / Kung-Fu Scrat ») à la fin de chaque partie ; `FUN_00497640`
  (événements) reçoit `kind 0x45` (=69) quand le record est battu, sinon
  `kind 0x34` (=52). La table `21_004` livrée ne contient que les kinds 1..52 ;
  la correspondance 69 → « battre le record » n'est pas résolue dans la table.
  Confiance **moyenne** (code) / **élevée** (kind 26).
- **Barème de récompense** : aucun barème chiffré (combien de pièces pour X
  points) n'est codé dans `libiceage.so` ; il dépend du magasin de réglages
  (§5.4) et du tirage « loterie » du serveur
  (`Minigame_KungFuScrat_Tuto_SpecialPrize` / `_ExclusivePrize`,
  `Minigame_KungFuScrat_Jackpot_Content`, clés sociales `SNS_*JackpotReward*`).
  Confiance **moyenne**. Piste : `Lottery_TreasureHunt_Minigame_*` (monnaie
  `\[29]` = glands) pour le tirage de fin de partie.

## 3. Sid's Egg Rescue (`SID_DIVING_MINIGAME`)

- **Déblocage** : niveau **30** (`21_018`, ligne `SID_DIVING_MINIGAME`,
  `lvl=30`) ; `.LANG` : `Minigame_SidDivingUnlockMessage` (« Reach Level 30 to
  unlock the Sid's Egg Rescue mini-game and help Sid dive after his T. Rex
  Egg! »). Confiance **élevée**.
- **Bâtiment** : `PIRATE_SHIP` (`MainLevelDescPirateShip`,
  `ElementName_Spe_UP13SidDiving` = « Sid's Egg Rescue »), débloqué au niveau
  **11** (`21_018`). On y joue en tapant le bateau de pirate
  (`MainHelp_Gameplay_SidDiving_Content`, `Quest_Task_UP13SidDivingT0_Task2`).
  Confiance **élevée**.
- **Tutoriel** (`TutorialsUP13_SidDiving_Popup1..6` + `PopupNoToken`) :
  récolte du bâtiment → tokens, puis œuf à la mer, swipe gauche/droite, bulles
  et poissons à pointes, grosses bulles pour un gros score, et partie gratuite
  automatique quand le joueur n'a plus de tokens (« no one will mind if you come
  along for free! »). Confiance **élevée** (`.LANG`).
- **Règles** (`Minigame_SidDivingInstructions1/2`,
  `MainHelp_Gameplay_SidDiving_Content`) : swipe latéral pour déplacer Sid et
  récolter des **bulles** ; éviter **Spiky Fish** et **Piranhas** ; plonger le
  plus loin possible pour gagner de grosses récompenses. Confiance **élevée**.
- **Écran de fin** (`Minigame_SidDiving_*`) : `ContinueText` (« Don't give up
  yet! »), `ContinueButton` (« Continue? %s %d »), `And`,
  `NewRecord` (« New Record! »), `AcornAcquired` (« Acorns Acquired ») →
  la récompense principale affichée est en **glands**. Confiance **élevée**
  (clés), **moyenne** (montants).
- **Analytics** : section `SidDivingVideo` (`FUN_007f35e0`, entrée/sortie).
  Confiance **élevée**.
- **Événements communautaires** : `MainComm_Event_SidDiving_Group/Personal`,
  `MainCommEvent_Title_SidDiving_01..04`. Confiance **élevée** (`.LANG`).
- Aucun état de jeu (spawns, vitesses, score) n'a été analysé dans le code :
  le champ de jeu est piloté par les réglages distants (§5.4). Limite notée.

## 4. Dino World

- **Déblocage** :
  - niveau **25** : entrée `DINO_WORLD` de `21_018`
    (`MainLevelDescDinoWorld1`, `.LANG` `MainLevelDescDinoWorld1` =
    « A whole new world has been found below the ice! You can even go there
    early if you like! ») ;
  - niveau **35** : entrée `DINO_WORLD_UNLOCK` (`MainLevelDescDinoWorld2`) ;
  - `FUN_00526f88` (montée de niveau) parcourt la liste des entrées de palier
    `this+0xaf0..+0xaf8` et compare `entry+0x84` (= colonne `lvl` de `21_018`)
    au niveau du joueur (`IceAgePlayerVO+0x280`) ; cas particulier
    `DINO_WORLD_UNLOCK` testé par nom (`FUN_00475988(entry+0x18,
    "DINO_WORLD_UNLOCK")`) avec un drapeau `player+0x350`.
  Confiance **élevée** (niveaux et liaison code/table).
- **Coût** : la littérature (wiki, `research/03-sources-publiques.md`) donne
  70 glands, coût dégressif jusqu'à gratuit au niveau 35 ; aucun littéral
  70/25/35 n'apparaît dans `libiceage.so` ni dans `21_018` → très probablement
  dans le magasin de réglages distant ou dans `21_023`/`21_024`. Confiance
  **moyenne** (wiki non confirmé par le code).
- **Boutique** : `MessageStoreInfoDinoUnlock` = « Unlock Dino World early! »
  (objet d'achat), `VIP_Benefit_FreeUnlockDinoWorld` = « Dino World is free to
  unlock at level 25 » (avantage VIP). Confiance **élevée** (`.LANG`).
- **Entrée / sortie** : `MessageToDinoWorld` (« Would you like to go to Dino
  World? ») référencée par `FUN_008184a0` ; dialogue de Buck
  `DinoWorldUnlockPrompt` (« Would you like to unlock Dino World right now? »),
  `Dialog_DinoWorldDialog0_1..5`,
  `_Dialog1_*`, `_Dialog1a_*`, `_Dialog2_*` ; quêtes `UP7DinoWorldVisit`
  (tapper l'entrée de la grotte), `UP7DinoWorldPlace`, `UP7DinoWorldReturn`
  (retour au village). Confiance **élevée** (`.LANG` + xréf de
  `MessageToDinoWorld`).
- **Contenu** : village séparé dans une jungle (« build a whole new village in
  a new jungle environment » — `MainHelp_Gameplay_DinoWorld_Content`), suivi
  des quêtes/animaux dans les deux villages, missions données par **Buck**
  (`Dialog_DinoWorldDialog*`, `TaskKind 45` = liste monde du Dino World,
  cf. `research/23-quest-rewards.md`). Confiance **élevée** pour le texte,
  **moyenne** pour le mécanisme de bascule (non décompilé).
- **Sauvegarde** : `IceAgeDinoMap` (carte du Dino World, `FUN_004bb05c`,
  `FUN_004bac50`, `FUN_004ba4fc`, `FUN_004ba74c`, `FUN_004b5114`,
  `FUN_007abba4`) et `IceAgeDTData` (données Dino World / événements) —
  toujours non décodés (cf. `research/21-savestates-and-breeding.md`).
  Confiance **élevée** sur les xréfs, format inconnu.
- **Quêtes Dino World** : ~200 entrées `.LANG` `Quest3_*Dino*` et
  `QuestTaskTracking_*Dino*` (construction, décorations, adjacency, hearts,
  hyrax, like) : purement textuelles, sans logique propre au Dino World hors
  les kinds génériques.

## 5. Tables

### 5.1 `21_018` — paliers de déblocage (`MainLevel*`) — **décodée**

Format (little-endian), 600 octets, 10 entrées :

```
u32 count
répété count fois :
  u16 len + nom (identifiant interne)        // ex. KUNG_FU_SCRAT
  u16 len + clé de description .LANG         // ex. MainLevelDescKFS
  u16 len + catégorie                        // "UI" ou "Environment"
  u16 a, u16 b, u16 c                        // identifiants numériques (rôle inconnu)
  u16 level                                  // niveau de déblocage
  u16 n + n × u16                            // liste (drapeaux/prérequis, rôle inconnu)
```

| # | nom | clé desc | catégorie | a | b | c | niveau | liste |
|---:|---|---|---|---:|---:|---:|---:|---|
| 0 | `KUNG_FU_SCRAT` | `MainLevelDescKFS` | UI | 501 | 360 | 383 | **3** | (0) |
| 1 | `SOCIAL` | `MainLevelDescSocial` | UI | 501 | 359 | 382 | **6** | (0,1) |
| 2 | `PIRATE_SHIP` | `MainLevelDescPirateShip` | Environment | 300 | 18 | 155 | **11** | (0) |
| 3 | `COLLECT_FRENZY` | `MainLevelDescSwipe` | UI | 4 | 59 | 477 | **15** | (0,1) |
| 4 | `HYRAX_TREE` | `MainLevelDescHyrax` | Environment | 206 | 11 | 387 | **20** | (0) |
| 5 | `HOLIDAY_KITS` | `MainLevelDescHolidayKits` | Environment | 302 | 5 | 5 | **22** | (0) |
| 6 | `DINO_WORLD` | `MainLevelDescDinoWorld1` | Environment | 9 | 2 | 2 | **25** | (1) |
| 7 | `SID_DIVING_MINIGAME` | `MainLevelDescSidDiving` | UI | 501 | 362 | 385 | **30** | (0) |
| 8 | `DINO_WORLD_UNLOCK` | `MainLevelDescDinoWorld2` | Environment | 9 | 2 | 2 | **35** | (1) |
| 9 | `HABITAT_CUSTOMIZATION` | `MainLevelDescHabitat` | UI | 501 | 361 | 384 | **40** | (0,1) |

- `level` : confirmé par `FUN_00526f88` (`entry+0x84`).
- `a`/`b`/`c` (probablement ids d'icônes/textes/ambiances) et `liste` : rôle
  **non déterminé**, confiance **faible**. 6 octets de fin non consommés.

### 5.2 `21_019` — types de bonus (248 octets)

Liste de clés (séparées par des longueurs) : `ACORNS`, `COINS`,
`DAILY_EVENTS`, `FEEDING`, `HEARTS`, `KUNG_FU_SCRAT`, `PROD_TIME`,
`QUEST_REWARDS`, `SID_DIVING`, `SNOW_PILE`, `UPGRADE_HABITATS`, `XP_REWARDS`,
`XTRARESOURCE_EVENT`, `FIND_SCRAT`. Les entrées `KUNG_FU_SCRAT` et
`SID_DIVING` confirment que les deux mini-jeux sont des sources de bonus
dédiées. Confiance **élevée** (contenu), **moyenne** (rôle exact).

### 5.3 Textes `.LANG` (anglais, `22.pak_000.bin`)

- Kung Fu Scrat : `Minigame_KungFuScrat_*` (≈60 clés : tuto, HUD, résultats,
  jackpot, classements, pause), `MainHelp_Gameplay_KungFu_Title/Content`,
  `MainLevelDescKFS`, `MessageStoreInfoKungFu`, `MarketKungFuScratReward`,
  `OpenGraph_*KFS*`, `SNS_*JackpotReward*`.
- Sid's Egg Rescue : `Minigame_SidDiving*`, `Minigame_SidseggRescue*`,
  `TutorialsUP13_SidDiving_*`, `MainLevelDescSidDiving`,
  `MainHelp_Gameplay_SidDiving_*`, `OpenGraph_Opengraph_Diving`.
- Dino World : `MainLevelDescDinoWorld1/2`, `MainHelp_Gameplay_DinoWorld_*`,
  `Dialog_DinoWorld*`, `MessageToDinoWorld`, `MessageStoreInfoDinoUnlock`,
  `VIP_Benefit_FreeUnlockDinoWorld`.

### 5.4 Magasin de réglages distant (limite principale)

Toutes les valeurs chiffrées du Kung Fu Scrat passent par
`FUN_004929b8(joueur, id)` @ `0x4929b8` → `FUN_0067cd78(cfg, id)` @ `0x67cd78`,
qui interroge deux `std::map<int,float>` internes (base + variante « +12.5 »).
Aucune table de l'APK (`21_015`, 1088 floats, testé : les ids 0x2d1/0x2e4/0x2ea
n'y correspondent pas) ne contient ces ids. Ils proviennent donc d'une
configuration distante (serveur Gameloft) non extractible de l'APK.

Ids rencontrés dans le mini-jeu (à implémenter comme paramètres réglables) :
`0x2d1` (durée), `0x2d2` (seuil), `0x2e4` (réarmement),
`0x2ea` (seuil jackpot), `0x2c1`/`0x2be`/`0x2e1`/`0x2bf` (bonus de score),
`0x2c3`/`0x2c4`/`0x2c7`/`0x2cb`/`0x2c8`/`0x2bd`/`0x2c0` (piranhas),
`0xa4..0xa7` (vitesses/échelle), `0x77+3L`/`0x78+3L`/`0x79+3L` (paliers).
Confiance **élevée** sur les ids et leur usage, **nulle** sur les valeurs.

## 6. Écrans et flux

| Écran / état | Source | Confiance |
|---|---|---|
| Accueil Kung Fu Scrat (règles + prix du jour + Play/Practice/Pay) | `Minigame_KungFuScrat_Tuto_*` | élevée |
| HUD score / temps / hit / combo / miss / bonus | `Minigame_KungFuScrat_HUD_*` | élevée |
| Écran de pause (retour, pub, confirmation) | `FUN_0053369c`, `_Pause` | élevée |
| Résultat (hit count, max combo, score, gains, « You receive: ») | `Minigame_KungFuScrat_Win_*` | élevée |
| Échec (retry payant en glands ou gratuit en practice) | `Minigame_KungFuScrat_Lose_*` | élevée |
| Jackpot (titre, partage, continuer) | `Minigame_KungFuScrat_Jackpot_*` | élevée |
| Nouveau record (titre/sous-titre/score) + classements ami/monde | `Minigame_KungFuScrat_NewHighScore*`, `_FriendLeaderboard`/`_WorldLeaderboard` | élevée |
| Tutoriel Sid's Egg Rescue (7 popups) | `TutorialsUP13_SidDiving_Popup1..6/NoToken` | élevée |
| Fin Sid's Egg Rescue (record, glands, continuer) | `Minigame_SidDiving_*` | élevée |
| Dino World (dialogue Buck, prompt d'accès, déblocage anticipé) | `Dialog_DinoWorld*`, `MessageToDinoWorld`, `DinoWorldUnlockPrompt`, `MessageStoreInfoDinoUnlock` | élevée |
| Sections analytics `enter_section/exit_section` | `KungFuScratVideo`, `SidDivingVideo`, `KungFuScratResult`, `KungFuScratMinigame` (`FUN_007f35e0`, `FUN_007a4cb4`) | élevée |

## 7. Limites

- Aucune valeur numérique de barème/récompense/prix n'est dans l'APK : tout
  passe par le magasin de réglages distant (§5.4). Les ids sont documentés
  pour permettre de brancher un profil de réglages local.
- Le champ de jeu de Sid's Egg Rescue n'a pas été décompilé (seuls l'accès, les
  textes, l'écran de fin et la section analytics sont établis).
- La bascule de monde (`IceAgeDinoMap` / `IceAgeDTData`) n'est pas décodée ;
  `MessageToDinoWorld` est référencée par `FUN_008184a0` mais le flux complet
  n'a pas été suivi.
- Les kinds d'événement `0x34` (52) et `0x45` (69) passés à `FUN_00497640`
  dépassent la plage documentée des 52 `TaskKinds` de `21_004` : à confirmer.
- Aucune capture d'émulateur n'a été utilisée pour valider les écrans.
- Le projet Ghidra de travail (`/tmp/ghidra_proj_m1`) est volatil ; conformément
  à la consigne, `/tmp/ghidra_proj` n'a pas été modifié.

## 8. Prochaines étapes

1. Localiser/capturer un échantillon du magasin de réglages distant (proxy ou
   cache de session) pour remplir les ids `0x77..0x79+3L`, `0x2d1`, `0x2ea`.
2. Décompiler la boucle de jeu de Sid's Egg Rescue (spawns, score, récompense
   en glands) pour un moteur déterministe.
3. Décoder `IceAgeDinoMap` / `IceAgeDTData` et le mécanisme de bascule de monde.
4. Confirmer par capture les écrans de résultat et le jackpot.

## 9. Contrat d'implémentation `reborn-core` (W1)

- `UnlockRules` reçoit les quatre niveaux extraits de `21_018` : Kung Fu Scrat
  (3), Sid's Egg Rescue (30), accès Dino World (25) et déblocage gratuit (35).
  Chaque valeur porte la provenance `21_018` et la confiance **élevée** ; le
  moteur ne duplique pas ces valeurs comme constantes de gameplay.
- `KungFuSettings` conserve les valeurs distantes par identifiant et provenance.
  Les identifiants connus sont utilisables, mais l'absence de valeurs dans l'APK
  signifie qu'aucun barème n'est construit par défaut. Les paliers et la formule
  observée dans `FUN_006a1f38` restent de confiance **moyenne**.
- `RewardScale` n'accorde une récompense qu'à partir de paliers fournis avec
  provenance ; un barème vide ne donne aucune récompense déterminée. Le mode
  `Practice` refuse un payout, conformément à `Minigame_KungFuScrat_Reward_Practice`.
- `MiniGameRun` garde les états de session, le score et les indicateurs publiés
  par les écrans (hits/combo pour Kung Fu Scrat, bulles/profondeur pour Sid).
  Les deltas de score et la récompense sont des entrées résolues, pas une
  simulation inventée : la boucle et les barèmes de Sid ne sont pas analysés.
- Les phases Kung Fu Scrat représentent démarrage, vagues, résultats, nettoyage
  et bonus jackpot temporisé (états moteur 1, 2, 3/4, 6/7, 8). La fin du bonus
  est pilotée par une durée injectée (6000 ms observés, confiance **moyenne**),
  et non par l'horloge système. Sid n'expose que plongée/résultats, car sa boucle
  de jeu n'a pas été décompilée.
- `DinoWorldProgress` représente l'état de déblocage et les visites. Le coût
  d'achat anticipé reste fourni par l'appelant ; 70 glands et sa réduction
  progressive ne sont que des données wiki à confiance **moyenne**, pas une
  valeur par défaut. Le déblocage gratuit peut être explicitement accordé
  (notamment le bénéfice VIP référencé dans `.LANG`).
- Tous les temps de session sont des paramètres d'API. Aucune lecture de
  l'horloge système n'est effectuée.

## 10. Compléments C4 — barèmes, tables et loterie (26 décembre 2026)

Vérification en lecture seule de `/tmp/ghidra_proj` (`Info.java` confirme
`imageBase=00100000`) et du cache. Détail complet dans
`research/54-recompenses-minijeux.md`.

- **Aucun barème chiffré dans le client** : l'état 3/4 de `FUN_006a3608` met à
  jour le record, la quête 26 (`FUN_006c6428`), le classement (`FUN_0050d26c`)
  et un événement analytique (`FUN_00847e6c`/`FUN_0068eb28`), sans crédit de
  devise. Les valeurs passent par `FUN_004929b8` → `FUN_0067cd78` (maps distantes
  `int → f32`, valeur par défaut `DAT_01666898` si l'id est absent).
- **Kung Fu Scrat, confiance élevée** : durée du bonus jackpot = **6000 ms**
  (littéral `this+0xb3c = 6000` dans `FUN_006a3608`) ; après la cible, le
  palier `L` passe à `FUN_0072ac14() % 5 + 10` si `this+0x838 < 0`, sinon
  `% 5 + 5`. Formule des paliers `FUN_006a1f38` reconfirmée.
- **Sid's Egg Rescue / chasse au trésor** : `FUN_006db16c` et `FUN_006dc558`
  affichent `Lottery_TreasureHunt_Reward_Title` ; `FUN_006e0264` ne crédite
  aucune devise. Les noms de champs `.rodata` `DivingObjectPrize`,
  `DivingObjectPrizePool`, `DivingObjectPool`, `DivingObjectPiranha`,
  `DivingObjectSid` indiquent une configuration LiveOps serveur (confiance
  élevée sur les noms, moyenne sur l'usage).
- **Loterie / roue** : `FUN_00893864`, `FUN_00893b48`, `FUN_008a6f5c` et
  `FUN_008a7518` parsent des champs JSON LiveOps (`LotteryType`,
  `LotteryTieredPrizeSet`, `LotteryCurrencyTier`, `LotteryPrizeType/Amount/
  MaxCount/Weight/ID/UniqueID`, `LotteryCurrencyCostPerSpin`, etc.).
  `FUN_008ae348` charge `LiveOpLotteryEventUnitTest.xml` (test).
  `IceAgeLotteryData` (`FUN_004b6b34`/`FUN_004b79d0`, XTEA `0x7fa1e9`) ne
  contient que l'état. `FUN_00817d14`/`FUN_008194c8`/`FUN_00819838` animent la
  roue avec des réglages distants `0x41f..0x427`, `0x451..0x459`.
- **Table `21_020`** : le préchargeur `FUN_004c3ed8` charge l'index `0x14` et
  `FUN_006cc9a0` → `FUN_006cce70` ; `FUN_008360f8` lit exactement `str, u32,
  str, str` et `FUN_006cc3c4` insère l'entrée par nom dans une map
  (`manager+0x190`). Cache : une entrée `"Ice Age Adventures"`, `364`,
  `"EPIC"`, `"EPCI"`. Schéma confirmé (élevée), rôle non établi (basse).
- **Table `21_018`** : reconfirmée (10 entrées, 6 octets nuls finaux) ; elle
  ne contient que des paliers de déblocage, pas de récompense.
