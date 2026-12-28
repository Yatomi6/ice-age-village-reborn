# 64 — Carte Ghidra des panneaux UI (P = 0…115)

> **Mise à jour du 28 décembre.** Carte historique. Consulter [la synthèse des dossiers ultérieurs](75-audit-dossiers-ui.md) avant de reprendre les identifications de P13, P29 et P30, ou les éléments sans dessin propre. Les conclusions de la présente carte conservent leur date et leur degré de confiance initial.

Analyse statique du 27 décembre 2026 (tâche C21). Projet Ghidra **privé**
`~/tmp/ghidra_proj_c21`, copie de `~/tmp/ghidra_proj_e7`, binaire
`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
base d'image `0x100000`. Les journaux et sorties brutes restent hors dépôt
(`/home/yatomi/tmp/c21/`). Commandes et vérifications :
[transmission](../docs/archive/progress/cartographie-ui.md).

**Adresse Ghidra = vaddr ELF + 0x100000**. Toutes les adresses et offsets
sont hexadécimaux, les identifiants de panneau `P` et les tailles de corps
sont décimaux. Niveau de confiance indiqué par ligne (élevé = lecture
directe du code ou chaîne référencée par le corps, moyen = faisceau
d'indices, bas = piste). Ce document est une synthèse : aucun pseudocode
n'est recopié.

## 1. Méthode

Le bloc UI est fusionné dans une seule FDE (`55e820`–`5de9fc`, cf.
[30 §2](30-interface-1to1.md)). Trois scripts de lecture ont été ajoutés
(section 7) et exécutés sur la copie privée, sans toucher aux projets
d'origine :

1. `UiPanelMap.java` lit la table de dispatch `1659640`, puis parcourt en
   largeur, pour chaque `P`, les instructions atteignables depuis la cible
   (arrêt sur l'épilogue `5cc1dc`, hors bornes, ou `br` indirect). Il
   collecte les chaînes référencées, les cibles d'appel et le nombre de
   bras des tables de sous-dispatch.
2. `UiPanelFind.java` attribue une chaîne à un `P` en joignant l'adresse de
   l'instruction qui la référence aux ensembles d'adresses précédents
   (contrôle croisé indépendant du premier script).
3. `UiSlice.java` décompile une tranche bornée quand l'interprétation d'un
   corps le nécessite (dispatcheur, petits panneaux, délégués).

Les ouvertures de panneau ont été vérifiées à la source :
`FUN_00497640(ui, id, 0, 1)` est **l'ouvreur de panneau** (son `switch`
porte sur `param_2`, l'identifiant de panneau) et `FUN_004bcc38(ui, id)` le
**fermeur** ([30 §3](30-interface-1to1.md)). Les callbacks du HUD documentés
en [63](63-hud-code.md) ont été décompilés pour relever l'identifiant
réellement passé.

## 2. Faits structurels vérifiés

- **Dispatch** (`55e9a4`–`55ea74`) : `cmp w28,#0x73` puis `b.hi 5cc1dc`,
  ensuite `ldrsw x8,[x10, x8, LSL #2]` avec `x10 = 0x1659640` et
  `br x8`. La tranche décompilée confirme
  `(*(code *)(&DAT_01659640 + *(int *)(&DAT_01659640 + P * 4)))` sous la
  garde `P < 0x74`. **P = 0…115**, 116 entrées i32 signées relatives à la
  base de table. `P = 0` → `5614fc`, conforme à C19.
- **Épilogue commun** `5cc1dc` (restauration de pile + `ret`, garde
  `__stack_chk_guard`). **21 panneaux** y aboutissent directement, donc
  n'ont aucun bras de dessin dans `55e820` : 15, 16, 31, 32, 38, 50, 54,
  65, 66, 67, 71, 72, 73, 74, 75, 76, 77, 81, 87, 97, 105.
- **Bras partagés** : `55ea78` (P=92, 106, 107) appelle `6438a8` puis
  `8182e8` (thunk de `8af8e0`) en lui passant `P` ; `55eb20` (P=93, 94, 95)
  appelle `643050` puis `7d79ac` ; `55eb40` (P=100, 101) appelle `643858`
  puis `824c48` ; `55ec48` (P=96) appelle `645278` puis `803490`. Ces
  branches délèguent le rendu hors de la FDE.
- **Constantes spéciales** : le test de masque `55e96c`–`55e98c`
  (`P <= 0x2d` et bit posé dans `0xc0d200000002000`) ne concerne en
  pratique que **P=13 et P=45** (bits 13 et 45) : ces deux panneaux
  reçoivent des constantes `w23`/`w24` distinctes (`0x0a4cb7ff` /
  `0x05265c00`) avant le dispatch.
- **Sous-dispatch** : chaque panneau à fiches possède une ou plusieurs
  tables de sous-bras (index par le rang de fiche `i`), par exemple
  `165a888`/`165a974`/`165a9cc` pour P=0. La colonne « bras » du tableau
  donne le nombre d'entrées de sous-table résolues automatiquement ; les
  valeurs élevées (P=12, 41, 44, 58, 90, 103) sont des panneaux
  génériques à dizaines de variantes.

## 3. Carte des panneaux

Colonne « corps » = nombre d'instructions atteignables (plafonné à 4000,
les plus grands panneaux sont tronqués) ; « bras » = entrées de
sous-table ; « API » = fonctions utilitaires appelées, sans préfixe
`FUN_`. Sauf mention contraire, les clés citées sont des chaînes
référencées par le corps du panneau.

| P | entrée | corps | bras | rôle probable | preuve | API | confiance | à confirmer |
|---|---|---|---|---|---|---|---|---|
| 0 | `5614fc` | 1136 | 3 | HUD du village | `MessageHUD_Tools_Menu/Social`, `sfx_ui_retract`, `Achievement_Popup_Complete`; sous-table `165a9cc` | 54313c sprite, 619cb0 libellé, 4db290 fiche, 73f004 clip, 72ea74 clé | élevée (C19) | positions absolues, drapeaux dynamiques |
| 1 | `561ab0` | 1214 | 3 | Chargement / astuce | `MessageLoadingScreenHintTip` | 72ea74, 53f500 | élevée | variantes de mise en page |
| 2 | `56201c` | 1139 | 5 | Popup famille complète | `MessageFamilyComplete_Title/Desc/Info`, `MarketCollectionReward_Reward`, anims `ani_*` | 6e1f58, 78b9a0, 72ea74 | élevée | liste exacte des familles |
| 3 | `561e2c` | 120 | 2 | Petit panneau (2 variantes) | aucune chaîne ; appels texte/dessin proches de P=4 | 53f500, 53f6d8, 6f4280, 78e550 | basse | rôle non établi |
| 4 | `561000` | 182 | 1 | Popup nursery « GotSick » | `MessageBreedingMenu_GotSick2` | 72ea74, 78e550 | élevée | — |
| 5 | `5611d8` | 42 | 1 | Petit panneau (1 variante) | aucune chaîne | 53f500, 53f910, 6435bc | basse | rôle non établi |
| 6 | `562560` | 2279 | 1 | Menu contextuel d'entité | `MessageContextButton{PutAway,Move,Buy,ChangeHabitat,Baby*}` | 54313c, 4db290, 73f004 | élevée | sélection de l'action selon l'entité |
| 7 | `5627dc` | 1450 | 1 | Menu contextuel de décoration | `MessageContextButtonMove/PutAway`, `MarketDecoration_Desc_Line2`, `MessageContextButtonMinigameKungFuScrat` | 4db290, 73f004 | moyenne | distinction avec P=6 |
| 8 | `561d64` | 50 | 1 | Petit panneau (1 variante) | aucune chaîne ; module sprite 78b758/85677x | 6ce2e4, 78b758, 79523c, 856774/78c/854 | basse | rôle non établi |
| 9 | `56259c` | 1329 | 3 | Récompense de quête | `Ad_Quest_Congrats`, `Quest_Reward`, `Ad_Quest_DoubleRewards`, `XP_Game_Enhanced`, `MainOKLabel` | 542f48, 72ea74 | élevée | formules de récompense |
| 10 | `563088` | 781 | 0 | Panneau Home Tree | `UP8_HomeTree1..3`, `Network_WorldMap_Title` | 78b9a0, 6e1844 | moyenne | lien exact avec la carte du monde |
| 11 | `563060` | 3871 | 10 | Grand panneau à grille (~10 variantes) | aucune chaîne ; 20× `543434`, 6× `78e550`, 5× `683f84` | 543434, 78b9a0, 6e1844 | basse | rôle non établi |
| 12 | `562200` | 4000 (tronque) | 200 | Menu principal / pause + console debug | `MainHelp`, `MainSettings`, `MainAbout`, `MainPrivacyPolicy`, `MainTermsOfUse`, `DEBUG CONSOLE`, `Quest Cheat`; ouvert par `497640(ui,0x0c)` (callback HUD i=91) | 497640, 4bcc38, tableau à ~200 bras | élevée | sous-bras debug à isoler |
| 13 | `560a84` | 250 | 2 | Boutique (Mainstore) | ouvert par `497640(ui,0x0d)` (callback HUD i=83 → `4945ec`); aperçu article `61cda4` : `MessagePlace`, `ani_sloth`, `deco_sign` | 61cda4, 683f84, 664c70/664c94 (état bouton), 4db290 | élevée (code) / moyenne (contenu) | clés `Mainstore_category_*` absentes du binaire (générées ?) |
| 14 | `56363c` | 90 | 1 | Popup Coppa invalide | `MessageCoppa_invalid` | 72ea74, 78e550 | élevée | — |
| 15 | `5cc1dc` | 90 | 0 | Sans bras de dessin | cible = épilogue `5cc1dc` | — | élevée (fait) | rôle inconnu |
| 16 | `5cc1dc` | 90 | 0 | Sans bras de dessin | cible = épilogue `5cc1dc` | — | élevée (fait) | rôle inconnu |
| 17 | `560da0` | 73 | 0 | Panneau alertes | `MainAlerts` | 72ea74, 78e550, 792d90 | moyenne | contenu |
| 18 | `564408` | 1595 | 6 | Menu communauté / Gameloft | `MainGameloftConnect`, `MainCustomerSupport`, `MainNews`, `MainMoreFreeGames`, `MainForum` | 4bcc38 (retour titre) | élevée | — |
| 19 | `561248` | 2148 | 4 | Élevage / Nursery | ouvert par `497640(ui,0x13)` (callback HUD i=87 → `494228`) ; chaînes partagées `MarketCancelLabel`, `MainLiveOps_HolidayStore`, `MessageHUD_Tools_Shop/Customize` | 4db290, 73f004 | moyenne (ouverture élevée, contenu à confirmer) | réutilisation de code boutique à vérifier |
| 20 | `562b50` | 835 | 2 | Achat d'extension | `MessageBuyExpansion`, `MessageBuyExpansionTitle`, `TutorialsnoCost`; xref `Tutorials` à `5986a8` | 72ea74, 78e550 | élevée | — |
| 21 | `560928` | 87 | 1 | Inventaire | `MessageInventory_Title`; `4bcc38` cas 0x15 → `552ddc` | 54313c, 4db290 | élevée | — |
| 22 | `56132c` | 2574 | 0 | Bonus quotidien | `DailyBonus_Day1..5`, `MessageDailyBonusRestoreMessageVideo`, `MessageWatch_Video`, `MessageAcornCost` | x5 référence, `MainOKLabel` | élevée | — |
| 23 | `562478` | 2591 | 8 | Popup collection terminée | `MessageCollectionComplete_Title/Desc/Button_OK/Button_Share`, `MarketCollectionReward_Reward` | 6e1f58, 72ea74 | élevée | — |
| 24 | `561a64` | 207 | 0 | Dialogue de quête | `Quest_AcceptBTN` (xref `16607ad`) | 72ea74 | élevée | boutons accepter/refuser/go-to |
| 25 | `562dec` | 64 | 0 | Contact / support | `Contact_Contact_Menu_Title` | 72ea74 | élevée | — |
| 26 | `5619e8` | 5 | 0 | Politique Gameloft | corps = `bl 61dc74` → `Android_IAPL_GameloftPolicy_Pub` | 61dc74 | moyenne | contenu web local |
| 27 | `56069c` | 71 | 0 | Choix de langue | `MainLang_Title` | 72ea74 | élevée | — |
| 28 | `560584` | 114 | 1 | Messages / boîte de réception | `MessageMessagesTitle` | 72ea74 | élevée | — |
| 29 | `5619fc` | 23 | 0 | Petit panneau (aucune chaîne) | sous-table `165a80c` non résolue | 3b80f0 | basse | rôle et table de sous-dispatch |
| 30 | `561f40` | 56 | 0 | Collections | ouvert par `497640(ui,0x1e)` (callback HUD i=85 → `4cc148`) ; sous-table `165eb84` non résolue | 3b80f0 | moyenne (ouverture élevée) | tables de sous-dispatch ; contenu |
| 31 | `5cc1dc` | 56 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 32 | `5cc1dc` | 56 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 33 | `562eec` | 188 | 0 | Confirmation vendre / ranger | `MessagePutAway`, `MessageSell` | 72ea74 | élevée | — |
| 34 | `562008` | 5 | 0 | Crédits | corps = `bl 61e5f0` → `MainCredits_Title`, chaîne de version `3.6.9a` | 61e5f0 | élevée | — |
| 35 | `55ff0c` | 447 | 1 | Panneau à grille 16 items | 16× `54313c` (sprites), 8× `6647a4` | 514d2c (clip 0x23), 6647a4 | basse | rôle non établi |
| 36 | `561074` | 170 | 1 | Panneau textuel | 2× `72ea74`, zone clip `566e3c` | 72ea74, 78e550 | basse | clés construites dynamiquement |
| 37 | `563110` | 184 | 2 | Popup collection (titre) | `MessageCollectionComplete_Title` | 72ea74 | moyenne | variante de P=23 |
| 38 | `5cc1dc` | 184 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 39 | `55f5a8` | 282 | 0 | Quitter / réessayer | `MainQuit`, `MainRetry` | 72ea74 | élevée | — |
| 40 | `56047c` | 66 | 0 | Popup OK | `MainOKLabel` | 72ea74 | élevée | message affiché |
| 41 | `562818` | 4000 (tronque) | 200 | Panneau générique multi-variantes | ~200 entrées ; `DailyBonus_*`, `MessageBuyExpansion1`, `Contact_Contact_Menu_Title`, `IOS_IAPL_RealMoney`, `Minigame_KungFuScrat_Jackpot_Content` | table `1659cb0` | basse/moyenne | rôle exact (popups cumulés ?) |
| 42 | `5601f8` | 305 | 1 | Téléchargement | `MessageDownloadPrompt`, `MessageDownloadRequiredPrompt` | 72ea74 | élevée | — |
| 43 | `55fc38` | 392 | 0 | Confirmation achat espèces / erreur réseau | `MessagePleaseWait`, `Network_Error_Timeout`, `MessageCashConfirmYes/Cancel` | 72ea74 | élevée | — |
| 44 | `5612d0` | 4000 (tronque) | 200 | Panneau générique multi-variantes | `Network_WorldMap_*`, `SNS_*`, `Cloud_*`, `Quest_Reward`, `ANIMAL_LEVEL_Level` | table `165a2f4` (37 entrées) | basse/moyenne | rôle exact |
| 45 | `5620dc` | 1143 | 3 | Connexion SNS / Facebook | `SNS_Login_Button_Text`, `SNS_LoggedInAs`, `MessagePleaseWait` | 72ea74, 4cbf70 | élevée | — |
| 46 | `563400` | 327 | 0 | Options audio | `MainVFX`, `MainSound` | 72ea74 | élevée | — |
| 47 | `55f440` | 3549 | 1 | Panneau marché / projet | `MessageContextButton*`, `Ad_Video_*`, `MainPlayerProjectLevel`, `MainHolidayKitCompleted` | 54313c, 4db290 | moyenne | — |
| 48 | `5607b8` | 92 | 1 | Tutoriel mini-jeu | `Minigame_KungFuScrat_Tuto_Title` | 72ea74 | élevée | — |
| 49 | `56233c` | 79 | 1 | Popup OK | `MainOKLabel` | 72ea74 | élevée | — |
| 50 | `5cc1dc` | 79 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 51 | `5626a4` | 606 | 0 | Nom du village | `MainContinue`, `MessageHUD_Name`, `Android_NoVillanameKorean` ; ouvert par `497640(ui,0x33)` (callback HUD i=7 → `4cc6d0`) | 72ea74, 78e550 | élevée | — |
| 52 | `564888` | 268 | 1 | Fin de mini-jeu (rejouer) | `Minigame_Minigame_KungFuScrat_Playagain`, `Minigame_KungFuScrat_MoreRewards` | 72ea74 | élevée | — |
| 53 | `562530` | 417 | 4 | Progression en pourcentage | format `%d %%` | 792d90, 79521c/23c | moyenne | usage exact (téléchargement ?) |
| 54 | `5cc1dc` | 417 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 55 | `569b8c` | 74 | 0 | Panneau textuel (2 boutons) | aucune chaîne ; 2× `4db290` + 2× `619f8c` | 4db290, 619f8c | basse | rôle non établi |
| 56 | `55f9f4` | 194 | 0 | Cinéma / théâtre de film | `MessageMovieTheater_Intro`, `ElementName_Spe_Movie` | 72ea74 | élevée | — |
| 57 | `55f47c` | 259 | 0 | Invitation voisin | `MessageInviteNeighbor`, `Network_WorldMap_VisitNPC` | 72ea74 | élevée | — |
| 58 | `564be8` | 4000 (tronque) | 200 | Popup générique multi-variantes | `Cloud_*`, `Minigame_*`, `Coppa_*`, `MessageWelcomePopup_2`… | table `16598fc` (~130 entrées) | basse/moyenne | rôle exact |
| 59 | `564740` | 126 | 2 | Connexion Facebook (cloud) | `Cloud_ConnectToFacebook`, `Cloud_ProblemConnectingFacebook` | 72ea74 | élevée | — |
| 60 | `55f8f0` | 183 | 0 | Erreur cloud | `Cloud_ProblemConnectingCloud`, `MainYes/MainNo` | 72ea74 | élevée | — |
| 61 | `562ce8` | 183 | 0 | Cloud : plus de sauvegardes | `Cloud_NoMoreSaves`, `MainYes` | 72ea74 | élevée | — |
| 62 | `563304` | 70 | 0 | Chargement | `MainMiscLoading` | 54313c | élevée | — |
| 63 | `55f7e4` | 244 | 4 | Conflit de sauvegarde cloud | `Cloud_KeepCurrent`, `Cloud_DownloadAndOverwrite`, `Cloud_ExpansionsNotSupported`, `Cloud_SaveCorrupted` | 72ea74 | élevée | — |
| 64 | `564568` | 99 | 0 | Récupération cloud | texte placeholder « We will now attempt to retrieve… » | 72ea74 | moyenne | — |
| 65 | `5cc1dc` | 99 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 66 | `5cc1dc` | 99 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 67 | `5cc1dc` | 99 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 68 | `56422c` | 241 | 2 | Jackpot mini-jeu / Coppa | `MessageCoppa_Jackpot`, `Minigame_KungFuScrat_Jackpot_Content` | 72ea74, 81def0 | élevée | — |
| 69 | `55ee70` | 241 | 2 | Nouveau record mini-jeu | `Minigame_KungFuScrat_NewHighScoreTitle`, `…Subtitle`, `…SubtitleNoCoppa` | 72ea74 | élevée | — |
| 70 | `5649e0` | 88 | 2 | Félicitations | `CONGRATULATIONS!` | 54313c | moyenne | contexte d'ouverture |
| 71 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 72 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 73 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 74 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 75 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 76 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 77 | `5cc1dc` | 88 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 78 | `564cf4` | 263 | 1 | Skip extension Dino | `MessageDinoExpansionSkip_OFT` | 72ea74, 4cb630 | élevée | — |
| 79 | `563548` | 245 | 0 | Confirmation Oui/Non | `MainYes`, `MainNo` | 72ea74 | moyenne | message porté par l'appelant |
| 80 | `5637a4` | 674 | 1 | Panneau à grille 33 items | 33× `54313c`, `61cba4` (fiche 0x50), `514d8c` (clip 0x50) | 514d8c, 61cba4 | basse | rôle non établi |
| 81 | `5cc1dc` | 674 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 82 | `560bd4` | 316 | 0 | Confirmation de connexion | `MessageCashConfirmCancel`, `MessageConnect` | 72ea74 | moyenne | — |
| 83 | `564608` | 78 | 1 | Envoi de message | `MessageSend` | 72ea74 | moyenne | — |
| 84 | `55f04c` | 73 | 1 | « Play now » | `MessagePlayNow` | 543028 | moyenne | — |
| 85 | `56484c` | 3358 | 1 | Panneau de collecte | `MainCollectButton`, `MainRushCollectTimer`, `MessageContextButton*` | 54313c, 4db290 | moyenne | distinction avec P=86 |
| 86 | `564aa0` | 1318 | 1 | Panneau de collecte (variante) | `MainCollectButton`, `MainRushCollectTimer`, `Move/PutAway` | 4db290 | moyenne | distinction avec P=85 |
| 87 | `5cc1dc` | 1318 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 88 | `5615f0` | 498 | 1 | Alerte Sid's egg rescue | `Minigame_SidseggRescueExclamation` | 72ea74 | élevée | — |
| 89 | `565110` | 1039 | 6 | Fin de mini-jeu Sid's egg | `Minigame_SidseggRescue`, `Minigame_KungFuScrat_MoreRewards` | 6e1844, 72ea74 | élevée | — |
| 90 | `564370` | 4000 (tronque) | 200 | Achats intégrés (IAP) | `MessageIAP_Popup_GetItNow/NotEnough/NeedAmount_Coins/Acorns`, `IOS_TimedEventsTitle`, `IOS_IAPL_RealMoney`, `MessageBreedingMenu_Unlock1` | table `1659f80` | élevée | variantes par plateforme |
| 91 | `55f170` | 146 | 0 | Aide / écran précédent | `MainButtonPrevious` | 72ea74 | moyenne | — |
| 92 | `55ea78` | 8 | 0 | Délègue hors FDE | `bl 8182e8(ui,0x5c,…)` | 8182e8 (thunk 8af8e0) | moyenne | sémantique du handler externe |
| 93 | `55eb20` | 8 | 0 | Délègue hors FDE | `bl 7d79ac` | 7d79ac | basse | rôle |
| 94 | `55eb20` | 8 | 0 | Délègue hors FDE | bras partagé `55eb20` (`7d79ac`) | 7d79ac | basse | rôle |
| 95 | `55eb20` | 8 | 0 | Délègue hors FDE | bras partagé `55eb20` (`7d79ac`) | 7d79ac | basse | rôle |
| 96 | `55ec48` | 14 | 1 | Délègue hors FDE | `bl 803490` (police 0x51a) | 803490 | basse | rôle |
| 97 | `5cc1dc` | 14 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 98 | `55ee00` | 161 | 0 | Disclaimer Italie ANMP | `Android_Italy_Disclaimer_ANMP` | 72ea74 | élevée | — |
| 99 | `55fd78` | 426 | 1 | Disclaimer / COPPA | `MessageDisclaimer_Accept`, `MessageCoppa_Begin`, `Android_Disclaimer_Text_ANMP`, `MessageDisclaimer_Text3` | 72ea74, 4bcc38 (cas 99 → clavier virtuel) | élevée | — |
| 100 | `55eb40` | 8 | 0 | Délègue hors FDE | `bl 824c48` | 824c48 | basse | rôle |
| 101 | `55eb40` | 8 | 0 | Délègue hors FDE | bras partagé `55eb40` (`824c48`) | 824c48 | basse | rôle |
| 102 | `55fb30` | 159 | 2 | Panneau module 81ae… | aucune chaîne ; 8× `645494`, `81ae0c..7c` | 645494, 81ae0c | basse | rôle non établi |
| 103 | `55ec80` | 4000 (tronque) | 200 | VIP | `VIP_Title_VIP`, `%i[%i] to reach %s. Get more?`, `MainRestore`, `MessageHUD_Quest`, `IOS_RateGame_Rate_*` | table `165a710` | élevée | paliers et avantages |
| 104 | `564adc` | 126 | 2 | Panneau (2 variantes) | aucune chaîne | 72ea74, 78e550 | basse | rôle non établi |
| 105 | `5cc1dc` | 126 | 0 | Sans bras de dessin | cible = épilogue | — | élevée (fait) | rôle inconnu |
| 106 | `55ea78` | 8 | 0 | Délègue hors FDE | `bl 8182e8` | 8182e8 | basse | rôle |
| 107 | `55ea78` | 8 | 0 | Délègue hors FDE | `bl 8182e8` | 8182e8 | basse | rôle |
| 108 | `560ec4` | 111 | 0 | Contact / support (variante) | `Contact_Contact_Menu_Title` | 72ea74 | élevée | — |
| 109 | `55f238` | 4000 (tronque) | 1 | Amélioration de niveau d'animal | `ANIMAL_LEVEL_*` (Level, UpgradeAmount_Coins/Acorns, XPAmount, MaxLevel…) | 4db290, 54313c, 72ea74 | élevée | formules |
| 110 | `56326c` | 200 | 1 | Panneau module 7f9… | aucune chaîne ; `7f7ed4`, `7f8bbc`, `7f935c`, `7f93e4`×5 | 644444, 7f9xxx | basse | rôle non établi |
| 111 | `55ecbc` | 113 | 0 | Panneau textuel | aucune chaîne ; `72ea74`, 2× `73f004` | 61bbbc, 72ea74 | basse | clés dynamiques |
| 112 | `565350` | 244 | 0 | Alertes glands | `MainAlerts_Acorn_Confirmation`, `MainOnLabel`, `MainOffLabel` | 72ea74 | élevée | — |
| 113 | `55eb60` | 125 | 0 | Disclaimer « continuer » | `MessageDisclaimer_AcceptContinue` | 72ea74 | élevée | — |
| 114 | `55efb4` | 183 | 0 | Notice | `MessageLearn_more`, `MessageDisclaimer_Accept`, `notice.content.notice` | 72ea74, 545ef8 | élevée | — |
| 115 | `55f274` | 214 | 2 | Notice / disclaimer | `notice.content.notice`, `MessageDisclaimer_Text3` | 72ea74, 543028 | élevée | — |

## 4. Ouvertures confirmées depuis le HUD (P=0)

| Bouton HUD (`63`) | Callback | Chaîne décompilée | Panneau ouvert |
|---|---|---|---|
| i=83, suffixe `Shop` | `4945ec` | `497640(ui,0x0d,0,1)` | **13** Boutique |
| i=85, suffixe `Collection` | `493fcc` → `4cc148` | `497640(ui,0x1e,0,1)` | **30** Collections |
| i=87, suffixe `Breeding` | `4d0708` → `494228` | `4bcc38(ui,0x13,0)` puis `497640(ui,0x13,0,1)` | **19** Élevage |
| i=91, suffixe `Menu` | `49e3a4` | ferme 14 panneaux puis `497640(ui,0x0c,0,1)` | **12** Menu |
| i=7 | `4cc6d0` | `497640(ui,0x33,0,1)` | **51** Nom du village |
| i=99, suffixe `Social` | `493de0` | ferme les tiroirs, chemin `4e590c` | non résolu ici |

`4bcc38` (fermeture) traite aussi des identifiants nommés par [30 §3](30-interface-1to1.md) :
`0x0c`/`0x12` → musique `m_title` et nettoyage (`641ec0`, `7f2360`),
`0x0d`/`0x15`/`0x1d` → `552ddc(ui,0)` (famille boutique, cf. P=13/21/29),
`0x13` → `552ddc` + drapeau `+0x1200e`, `0x1c` → `6439e8`/`7715fc`,
`0x59` (89) → clavier virtuel.

## 5. Ordre de priorité proposé pour le décodage détaillé

Justification : visibilité permanente d'abord, puis portes d'entrée
uniques vers plusieurs écrans, puis boucle de jeu quotidienne, puis
monétisation, puis écrans mutualisés, puis les cas rares.

1. **P=0 HUD** — seul panneau toujours dessiné, hôte des 5 callbacks qui
   ouvrent les autres écrans (tableau §4) ; déjà amorcé en C19.
2. **P=12 Menu/pause** — ouvert par le bouton Menu, il contient les clés
   `MainHelp`, `MainSettings`, `MainAbout`, `MainPrivacyPolicy`,
   `MainTermsOfUse`, `MainCustomerSupport` et la console de debug : c'est
   le hub de tous les écrans de réglage.
3. **P=13 Boutique** — ouvert par le bouton Shop ; c'est aussi le seul
   panneau dont l'aperçu article est fait par une fonction hors FDE
   identifiée (`61cda4` : `MessagePlace`, `ani_sloth`, `deco_sign`).
   Attention : `Mainstore_category_*` n'a **aucune référence** dans le
   binaire (chaîne construite ou supprimée) ; s'appuyer sur les tables
   `21_002` et sur les appels `6e1844`/`6e17c8`.
4. **P=30 Collections** (bouton Collection) — rôle confirmé par
   l'ouverture, mais ses sous-tables restent à résoudre : point dur à
   traiter tôt pour valider la méthode de sous-dispatch.
5. **P=19 Élevage/Nursery** (bouton Breeding) — rôle confirmé par
   l'ouverture ; ses chaînes sont partagées avec la boutique
   (`MarketCancelLabel`, `MainLiveOps_HolidayStore`), donc à décoder après
   P=13.
6. **P=103 VIP** et **P=90 IAP** — `VIP_Title_VIP`, paliers,
   `%i[%i] to reach %s. Get more?` / `MessageIAP_Popup_*` ; ce sont les
   deux plus grosses tables de sous-bras monétisation et ils sont
   atteignables depuis la boutique (donc après P=13).
7. **P=6 et P=7 menus contextuels d'entité** — interaction la plus
   fréquente dans le village (`MessageContextButton*`) ; P=6 est déjà
   touché par C19 (callbacks du HUD).
8. **P=109 amélioration d'animal** et **P=85/P=86 collecte** — boucle de
   jeu immédiate (`ANIMAL_LEVEL_*`, `MainCollectButton`,
   `MainRushCollectTimer`).
9. **P=22 bonus quotidien**, **P=2 famille complète**, **P=23/P=37
   collection terminée** — récompenses récurrentes, faible nombre de
   sous-bras.
10. **P=58, P=41, P=44 panneaux génériques mutualisés** — un seul décodeur
    couvre des dizaines de popups (cloud, COPPA, mini-jeux, accueil) :
    rendement élevé, mais nécessite la table de variantes complète.
11. **P=9 / P=24** récompense et dialogue de quête, puis **P=27** langue,
    **P=46** options audio, **P=51** nom du village, **P=17/P=112**
    alertes, **P=34** crédits.
12. **Mini-jeux** : P=89, P=52, P=69, P=68, P=48 (tutoriel), P=88 —
    écrans de fin de partie et HUD de mini-jeu.
13. **Reste** : cloud/COPPA/disclaimers (P=59…64, 98, 99, 113…115, 14),
    téléchargement (P=42, 53), et en dernier les **21 panneaux sans bras
    de dessin** (rôle inconnu, à traiter par recherche des appelants de
    `497640`, pas par la table de dispatch).

## 6. Limites

- **Périmètre du parcours** : le parcours en largeur s'arrête sur `br`
  indirect et sur l'épilogue ; deux sous-tables n'ont pas été résolues
  (P=29 : `165a80c`, P=30 : `165eb84`), et le compteur de bras peut
  déborder sur la table voisine pour les très gros panneaux (P=12, 41, 44,
  58, 90, 103 : valeurs à considérer comme un ordre de grandeur).
- **Code partagé** : plusieurs corps se rejoignent dans des queues
  communes ; une chaîne attribuée à un `P` peut provenir d'un bras
  partagé par plusieurs panneaux (cas noté pour P=19 et P=12).
- **Aucune validation à l'exécution** : ni capture, ni point d'arrêt, ni
  émulateur. Les rôles « élevés » reposent sur des chaînes référencées par
  le code ou sur une ouverture tracée ; « moyens » sur un faisceau
  d'indices ; « bas » sur des appels génériques.
- **Panneaux sans bras** : la table de dispatch ne dit pas leur rôle. Ils
  peuvent être dessinés par le monde 3D, par un autre gestionnaire, ou
  n'être que logiques.
- Les positions, tailles, polices et animations restent hors de cette
  tâche (voir C19 pour P=0).

## 7. Reproduction

```bash
d=~/tmp/ghidra_proj_c21   # copie privée de ~/tmp/ghidra_proj_e7
rungh() {
  bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
    "$d" iav -process libiceage.so -noanalysis -scriptPath "$PWD/tools/ghidra" -postScript "$@"
}
rungh Info.java 55e500 55e820 5614fc
rungh UiPanelMap.java "$HOME/tmp/c21/panelmap.txt"      # table + corps + chaînes + appels
rungh UiPanelFind.java "$HOME/tmp/c21/find.txt" Mainstore_category MessageBreedingMenu \
      MessageCollection VIP_ MessageIAP MessageDaily Network_WorldMap Tutorials Minigame_ Cloud_
rungh UiSlice.java "$HOME/tmp/c21/slices.txt" 55e9a4-55ea74 560a84-560b1c
rungh DecompAt.java 497640 4bcc38 4945ec 493fcc 4d0708 49e3a4 4cc6d0 4cc148 494228
```

## 8. Ce qui reste à confirmer

1. Résoudre les sous-tables de P=29 et P=30, puis vérifier les bornes des
   grosses tables (P=12, 41, 44, 58, 90, 103).
2. Identifier les 21 panneaux sans bras (P=15, 16, 31, 32, 38, 50, 54, 65,
   66, 67, 71…77, 81, 87, 97, 105) par leurs appelants de `497640`.
3. Rôle exact des panneaux à confiance basse : P=3, 5, 8, 11, 35, 36, 55,
   80, 102, 104, 110, 111 et des délégués hors FDE (P=92…96, 100, 101,
   106, 107).
4. Nature du panneau générique P=58/P=41/P=44 (table de variantes =
   liste de types de popups ?).
5. Confirmer par capture que P=13 est bien l'écran boutique et P=30
   l'écran collections, conformément aux chaînes d'ouverture.
