# 54 — Récompenses des mini-jeux, Dino World et loterie (C4)

Vérification statique en lecture seule de `libiceage.so` (projet Ghidra
`/tmp/ghidra_proj`, `-readOnly -noanalysis`, base d'image `0x100000`,
`adresse Ghidra = vaddr ELF + 0x100000`), des tables `~/iav-cache/tables/`
et du `.LANG` anglais `22.pak_000.bin`. Aucun test en jeu ni capture n'a été
utilisé. Les adresses citées sont des adresses **Ghidra**.

Niveaux de confiance : **élevée** = lecture directe du code/données avec
correspondance vérifiée ; **moyenne** = déduit du code ou des clés sans test
en jeu ; **basse** = hypothèse non vérifiée.

## 1. Conclusion

**Aucun barème de récompense chiffré des mini-jeux, de Dino World ou de la
loterie n'est présent dans le client (APK).** Les montants dépendent :

- d'un **magasin de réglages distant** pour Kung Fu Scrat (identifiants lus
  par `FUN_004929b8` → `FUN_0067cd78`) ;
- de **données LiveOps serveur** (JSON/XML) pour la loterie, le tirage
  « chasse au trésor » et la piscine de prix de la plongée (`DivingObjectPrize` /
  `DivingObjectPrizePool`), dont seuls les noms de champs sont dans le binaire ;
- d'un **prix fourni par l'appelant** pour le déblocage anticipé de Dino World
  (niveaux seuls décodés dans `21_018`).

La table `21_018` (paliers de déblocage) et la table `21_020` (schéma
`str, u32, str, str`) sont déjà décodées et couvertes par des parseurs/tests
dans `reborn_formats::tables_extra` ; aucune des deux ne contient de barème de
récompense. `RewardScale` dans `reborn-core` doit rester vide tant qu'un profil
ou une donnée source ne le remplit pas.

## 2. Kung Fu Scrat — aucun barème dans le client

### 2.1 Chemin de fin de partie (confiance élevée)

`FUN_006a3608` @ `0x6a3608`, états 3/4 (fin de partie), avec le score
`iVar3 = FUN_0064b2fc(this+0xafc)` :

1. Met à jour le record `IceAgePlayerVO +0x29c` et déclenche l'événement
   `FUN_00497640(player, 0x45, 1, 1)` si nouveau record, sinon
   `FUN_00497640(player, 0x34, 1, 1)`.
2. Appelle `FUN_006c6428(config, 0x1a, 1, 0, "", -1, -1, 1)` (TaskKind 26,
   « jouer à un mini-jeu »).
3. Soumet le score au classement via `FUN_0050d26c(player, score)` @
   `0x50d26c` → `ClientSNSInterface::postLeaderboardScore(0xc, "CgkI_7jY3vkNEAIQIg", score)`
   (si état réseau 3).
4. Émet un événement analytique `FUN_00847e6c(..., 0x6430/0x642f, 0x5c50, ...)`
   avec trois valeurs lues par `FUN_0068eb28` (code `0x50a3`/`0x50a5`/`0x2f4bf`)
   sur l'objet `FUN_00457600() + 0x2c0`. `FUN_00847e6c` est une fonction
   d'analytics/réseau, pas un crédit de portefeuille.

Aucun appel de crédit de devise (`FUN_008085cc` ou équivalent) n'apparaît dans
les états 3/4. Le montant affiché par « You receive: » (`Minigame_KungFuScrat_Win_Subtitle2`)
est donc calculé/appliqué hors de cette machine à états : écran de résultat dans
le **bloc UI fusionné** (non décompilable par Ghidra : FDE
`0x45e820..0x4de9fc` ELF, `research/30-interface-1to1.md` §2) ou par le
serveur/réglages distants. Confiance **moyenne** sur la localisation exacte,
**élevée** sur l'absence de barème dans le code de jeu.

### 2.2 Réglages distants (confiance élevée sur les ids, nulle sur les valeurs)

- `FUN_004929b8(player, id)` @ `0x4929b8` → `FUN_0067cd78(manager, id)` @
  `0x67cd78` : recherche de `id` dans deux maps `int → f32`
  (`manager+0x10` et `manager+0x28`), seconde valeur majorée de `12.5` ; si
  `id` est absent, retourne `DAT_01666898` (valeur non extraite du binaire).
- Paliers `L = this+0xa90` (`FUN_006a1f38` @ `0x6a1f38`) :
  `0x77+3L` (budget de temps), `0x78+3L` (cible de score), `0x79+3L`
  (points par unité), conformément à `research/28-mini-jeux-dino.md` §2.2.
  Confiance **élevée** sur la formule et les ids, **nulle** sur les valeurs.
- Jackpot : seuil `0x2ea` comparé au score/max ; durée du bonus **6000 ms**
  (littéral `*(int*)(this+0xb3c) = 6000` dans `FUN_006a3608`) →
  `FUN_005114f4` puis état 8. Confiance **élevée** pour 6000 ms.
- Progression des paliers : quand la cible est atteinte, `L` passe à
  `FUN_0072ac14() % 5 + 10` si `*(long*)(this+0x838) < 0`, sinon
  `FUN_0072ac14() % 5 + 5`. Confiance **élevée** (lecture de `FUN_006a3608`).
- Mode Practice : le drapeau `this+0xb38` saute le record et l'analytics ;
  aucun crédit n'est visible dans le code de jeu. Confiance **moyenne** pour
  la garantie « aucun gain », cohérente avec `.LANG`
  `Minigame_KungFuScrat_Reward_Practice` = « No rewards! ».

### 2.3 Textes et clés associées (confiance élevée sur les clés)

`Minigame_KungFuScrat_Reward` = « Reward! », `_Win_Subtitle2` = « You receive: »,
`_Tuto_SpecialPrize` / `_Tuto_ExclusivePrize` / `_Lottery_Timer`,
`_Jackpot_Content`, `_MoreRewards`. Ces libellés sont référencés uniquement
dans le bloc UI fusionné (xréfs `0x5824cc`, `0x583ab0`, etc., sans fonction
Ghidra). Aucun montant n'est codé en dur.

## 3. Sid's Egg Rescue / plongée et chasse au trésor

### 3.1 Boucle de plongée et affichage de récompense (confiance moyenne)

`FUN_006db16c` @ `0x6db16c` (machine à états de plongée : `m_minigame_water`,
`sfx_dive_fish_hit`, `sfx_dive_underwater_amb`, `sfx_dive_nis_end`) affiche :

- `Lottery_TreasureHunt_Reward_Title` lors du franchissement d'un seuil
  (`DAT_01658748`), via `FUN_0053f6d8` ;
- `Lottery_TreasureHunt_Reward_Title` également dans `FUN_006dc558` @
  `0x6dc558` (deux appels `FUN_00792d90`, indices `+2`).

`FUN_006e0264` @ `0x6e0264` (transition de fin de plongée) vérifie les jetons
(`FUN_00808580(manager, 2)`), met à jour des compteurs et émet un événement
analytique `FUN_00847e6c`. Il ne crédite aucune devise dans le code visible.

Le lien exact entre « Sid's Egg Rescue » et le tirage « chasse au trésor »
(`Lottery_TreasureHunt_*`) n'est pas entièrement résolu : les deux partagent
la mécanique de plongée, la récompense finale étant affichée par la clé
`Lottery_TreasureHunt_Reward_Title` ou `Minigame_SidDiving_AcornAcquired`
(bloc UI fusionné, xréf `0x58352c`). Confiance **moyenne**.

### 3.2 Configuration des prix de plongée : champs serveur (confiance élevée sur les champs)

Le binaire contient, dans `.rodata`, les noms de champs sérialisés suivants
(chaînes de type Gson/JSON, sans xréf directe de code) :

`DivingObjectPrize`, `DivingObjectPrizePool`, `DivingObjectPool`,
`DivingObjectPiranha`, `DivingObjectSid`, `InteractiveObject`,
`Probability`, `MaxRepeatCount`, ainsi que `sfx_bbl_acorn`, `sfx_bbl_large`.

Ces noms correspondent à une configuration LiveOps reçue du serveur
(`DivingObject*`) ; aucune valeur numérique de prix (glands, pièces,
probabilités) n'est présente dans l'APK. Confiance **élevée** sur la présence
des noms, **moyenne** sur le fait que la piscine de prix soit exclusivement
serveur (pas de valeur locale trouvée dans les 31 tables).

## 4. Loterie et roue (LiveOps serveur)

### 4.1 Parseurs de configuration LiveOps (confiance élevée)

| Fonction | Adresse | Champs JSON lus | Rôle |
|---|---:|---|---|
| `FUN_00893864` | `0x893864` | `LotteryType`, `ActivatePercent` | événement de loterie |
| `FUN_00893b48` | `0x893b48` | `IncludeClutters`, `ElementTemplateAffected`, `ElementTemplate`, `LotteryTieredPrizeSet`, `LotteryCurrencyTiers` / `LotteryCurrencyTier` | événement complet |
| `FUN_008a6f5c` | `0x8a6f5c` | `LotteryCurrencyType`, `LotteryCurrencyAmount`, `LotteryCurrencyDropPercent`, `LotteryCurrencyMaxHoursForFree`, `LotteryCurrencyCostPerSpin`, `LotteryCurrencyTabID` | palier de devise |
| `FUN_008a7518` | `0x8a7518` | `LotteryPrizeType`, `LotteryPrizeAmount`, `LotteryPrizeMaxCount`, `LotteryPrizeWeight`, `LotteryPrizeID`, `LotteryPrizeUniqueID` | un prix |
| `FUN_008ae348` | `0x8ae348` | charge `LiveOpLotteryEventUnitTest.xml` (démo) et `LiveOps.Event[*].StartDate/EndDate` | test/initialisation LiveOps |

Les noms `LotteryPrizeType`, `LotteryPrizeAmount`, `LotteryPrizeWeight`, etc.
sont des champs de configuration distante (chaînes `12LotteryPrize`,
`LotteryBackupPrize`, `LotteryTieredPrize`, `LiveOpLotteryEventUnitTest.xml`).
Aucune valeur de poids, de montant ou de prix n'est codée dans le binaire ni
dans les tables `21_0xx`. Confiance **élevée** sur les noms et le parseur,
**élevée** sur l'absence de valeurs locales de prix.

### 4.2 Sauvegarde et état (confiance élevée)

- `FUN_004b6b34` @ `0x4b6b34` (sauvegarde) et `FUN_004b79d0` @ `0x4b79d0`
  (chargement) manipulent `IceAgeLotteryData` avec la clé XTEA `0x7fa1e9`.
  La sauvegarde ne contient que l'état (compteurs, index de roue), pas les
  définitions de prix.
- `FUN_00819ddc`/`FUN_00819fc4` sérialisent/désérialisent l'objet roue
  (`+0xb8` palier/état, `+0x98` map de compteurs, `+0x38` liste d'index).
- `FUN_00817d14` @ `0x817d14`, `FUN_008194c8` @ `0x8194c8`,
  `FUN_00819838` @ `0x819838`, `FUN_00819a58` @ `0x819a58` animent la roue
  avec des réglages distants `0x41f..0x427` et `0x451..0x459` (via
  `FUN_004929b8`), sans définir de prix.

### 4.3 Chaîne « chasse au trésor » et loterie

Clés `.LANG` présentes (`22.pak_000.bin`) : `Lottery_TreasureHunt_Info_Title`,
`_Description`, `_Choice1..3`, `_Button1..3`, `_Minigame_Keep_Title/Button`,
`_Minigame_Next_Title/Button`, `_Reward_Title/Description/Button_Keep/Next/Continue`,
`Lottery_Title`, `Lottery_LotteryWheel_*`, `Lottery_CircusWheel_*`.
`Lottery_TreasureHunt_Reward_Description` (« Look at this amazing treasure you
found! ») et `_Button_Next` (« Get a bigger prize for %d [29] ») montrent que
la progression se paie en glands et que le trésor dépend du tirage. Aucun
montant n'est dans le client : la récompense provient de la configuration
LiveOps §4.1 ou du serveur. Confiance **élevée** sur les textes,
**moyenne** sur la répartition exacte client/serveur du tirage.

## 5. Tables `21_018` et `21_020`

### 5.1 `21_018` — paliers de déblocage (déjà décodée)

Schéma et 10 entrées : `research/28-mini-jeux-dino.md` §5.1. Vérification C4
sur le cache (lecture seule) : 600 octets, compteur 10, 6 octets nuls finaux.
`unlock_level()` = 4ᵉ `u16` fixe, confirmé par `FUN_00526f88` (comparaison de
`entry+0x84` au niveau joueur, `research/50-finalisation-donnees.md`).
Niveaux : Kung Fu Scrat 3, Sid's Egg Rescue 30, Dino World 25,
`DINO_WORLD_UNLOCK` 35. Aucune colonne de récompense. Confiance **élevée**
pour les niveaux, **basse** pour `a/b/c` et la liste.

### 5.2 `21_020` — schéma confirmé par le code (rôle non établi)

- Préchargeur `FUN_004c3ed8` @ `0x4c3ed8` charge les tables 3, 4 et 20
  (`FUN_0049f9fc(manager, 3/4/0x14, &len)`) et les transmet à
  `FUN_006cc9a0` @ `0x6cc9a0`. Celui-ci appelle `FUN_006cce70` @ `0x6cce70`
  pour `21_020`.
- `FUN_006cce70` boucle sur `u32 count`, instancie un objet `0x50` o puis
  appelle `FUN_008360f8` @ `0x8360f8` qui lit exactement, dans l'ordre :
  `str name` (`+0x00`), `u32` (`+0x48`), `str` (`+0x18`), `str` (`+0x30`).
  `FUN_006cc3c4` @ `0x6cc3c4` insère l'objet dans une map par `name`
  (`manager+0x190`) et une liste (`manager+0x1a8`).
- Cache local (40 octets, une entrée) : `name = "Ice Age Adventures"`,
  `value = 364`, `codes = ["EPIC", "EPCI"]`. Confiance **élevée** sur les
  frontières et les valeurs ; **basse** sur la signification (configuration
  divers/publicitaire ; aucun consommateur de jeu identifié, aucune valeur de
  récompense).

Le parseur `reborn_formats::tables_extra::parse_020_fields` (vue structurée) et
`parse_21_020` (vue historique fixe) couvrent ce schéma ; `parse_21_018` couvre
`21_018`. Aucun parseur n'encode de valeur de gameplay.

## 6. Dino World

- Déblocage : niveaux 25 (`DINO_WORLD`) et 35 (`DINO_WORLD_UNLOCK`) lus dans
  `21_018` et confirmés par `FUN_00526f88` (`entry+0x84`, `research/28` §4).
  Confiance **élevée**.
- Coût d'achat anticipé : aucun littéral 70/25/35 dans `libiceage.so` ni dans
  `21_018`/`21_020`. L'API `reborn-core` exige un prix `Sourced<u64>` fourni
  par l'appelant ; le wiki (70 glands, dégressif jusqu'à gratuit au niveau 35)
  reste de confiance **moyenne**. Aucune nouvelle valeur n'est ajoutée.

## 7. Provenance et confiance (synthèse)

| Affirmation | Provenance | Confiance |
|---|---|---|
| État 3/4 Kung Fu Scrat : record, quête 26, classement 0xc, analytics ; pas de crédit de devise | `FUN_006a3608` @ `0x6a3608`, `FUN_0050d26c` @ `0x50d26c`, `FUN_0068eb28` @ `0x68eb28` | élevée |
| Durée jackpot 6000 ms | `FUN_006a3608` (littéral `this+0xb3c = 6000`) | élevée |
| Tirage palier `rand%5+10` / `rand%5+5` | `FUN_006a3608` (`this+0x838 < 0`) | élevée |
| Ids de réglages `0x77+3L`, `0x78+3L`, `0x79+3L`, `0x2d1`, `0x2ea`, `0x2be/2bf`, `0x2c1/2e1` | `FUN_006a1f38`, `FUN_006a3608`, `FUN_004929b8` → `FUN_0067cd78` | élevée (ids), nulle (valeurs) |
| Prix de plongée définis par champs `DivingObjectPrize*` | chaînes `.rodata`, sans xréf directe | élevée (champs), moyenne (usage) |
| Loterie : prix lus depuis JSON LiveOps (`LotteryPrizeWeight` etc.) | `FUN_008a7518`, `FUN_00893864`, `FUN_00893b48`, `FUN_008a6f5c` | élevée |
| `LiveOpLotteryEventUnitTest.xml` = support de test LiveOps | `FUN_008ae348` @ `0x8ae348` | élevée |
| `IceAgeLotteryData` = état local XTEA `0x7fa1e9` | `FUN_004b6b34`, `FUN_004b79d0` | élevée |
| `21_020` = `str, u32, str, str`, inséré par nom | `FUN_006cce70`, `FUN_008360f8`, `FUN_006cc3c4`, chaîne de préchargement `FUN_004c3ed8`→`FUN_006cc9a0` | élevée (schéma), basse (rôle) |
| `21_018` niveaux de déblocage | `21_018`, `FUN_00526f88`, `research/28` §5.1 | élevée |
| Aucun barème chiffré dans l'APK pour mini-jeux/loterie | absence de tables/valeurs locales + parseurs LiveOps/réglages distants | élevée sur l'absence, moyenne sur la répartition serveur |

## 8. Limites

- Le bloc UI fusionné (`0x45e820..0x4de9fc` ELF) ne peut pas être décompilé en
  lecture seule : l'écran de résultat et le crédit final des récompenses n'ont
  pas été suivis instruction par instruction.
- Le contenu réel d'un profil de réglages distant et des JSON LiveOps n'est
  pas disponible dans l'APK : aucun montant concret ne peut être fourni sans
  capture réseau ou archive serveur.
- Le rôle de `21_020` et le partage exact entre Sid's Egg Rescue et la chasse
  au trésor restent à confirmer.
- Aucun test en jeu ni capture d'émulateur n'a été utilisé.
