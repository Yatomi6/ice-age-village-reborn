# 280 — Bateau pirate et Sid's Egg Rescue : ce qui existe, ce qui manque

Deuxième volet du lot « grands contenus ». Sources : dump
`~/tmp/reborn-exports/all.txt`, binaire privé
`~/apks/iav_work/lib/arm64-v8a/libiceage.so`, cache privé
`/var/tmp/reborn-p55.qVWSpREh` (`tables/21_018.bin`, `lang/22.pak_000.bin`,
`blobs/`), notes [28](28-mini-jeux-dino.md) et
[278](278-cinematiques-dialogues.md).

## 1. `Dialog_Pirate_*` : aucune référence

Les 20 clés `Dialog_Pirate_Gutt_*`, `Dialog_Pirate_Squint_*` et
`Dialog_Pirate_Shira_*` sont bien dans `lang/22.pak_000.bin` (7 séries de trois
répliques). Elles n'ont **aucune référence** :

- `python3 tools/cases.py --str 'Dialog_Pirate'` → 0 fonction ;
- `grep 'Dialog_Pirate' ~/tmp/reborn-exports/all.txt` → 0 ligne ;
- `grep -a -o 'Dialog_[A-Za-z_0-9]*' libiceage.so` → 214 clés `Dialog_*`,
  aucune `Dialog_Pirate_*` ;
- aucune table du cache (`21_0xx`, `19_0xx`) ne les cite.

La famille voisine `Dialog_StoryDialog_1..4_*` (14 clés) est dans le même cas.
Le format des clés n'est pas celui des séries réellement utilisées
(`Dialog_NewStoryDialog_<niveau>_<i>`, `Dialog_QuestStoryDialog_<quête>_<i>`) :
ce sont des contenus **morts** dans cette version, pas un dialogue de
cinématique. Conclusion : **il n'y a pas de cinématique du bateau pirate** à
réimplémenter.

## 2. Ce qui existe réellement

| Élément | Table `21_018` | Niveau |
|---|---|---|
| `PIRATE_SHIP` (bâtiment, catégorie `Environment`, ids `300 / 18 / 155`) | ligne 2 | **11** |
| `SID_DIVING_MINIGAME` (mini-jeu, catégorie `UI`, ids `501 / 362 / 385`) | ligne 7 | **30** |

Le binaire ne contient qu'un nom de classe `10PirateShip` (rodata, voisin de
`13NPC`) et le modèle `spe_pirate`, cité par `00533d54`, `007d5d08`,
`008c4fa0` et `006db16c` (moteur du mini-jeu, avec `sfx_dive_fish_hit`,
`sfx_dive_underwater_amb`, `sfx_countdown`, `m_minigame_water`).

Déclencheur : le palier de niveau 11 ouvre l'objet (écran de palier déjà
implémenté dans `level_up.rs`), puis le joueur **tape le bateau dans l'eau**
(`MainHelp_Gameplay_SidDiving_Content`). Le bateau n'est **pas** dans
`amz/start.data` (0 occurrence de « pirate ») : le jeu le place après achat.
Il n'existe aucune référence à un achat en boutique hors loterie
(`Lottery_Spe_PirateShip`).

## 3. Panneaux du mini-jeu

Le répartiteur de panneaux est le `switch` de `FUN_005e0850` : **numéro de case
= numéro de panneau** (même convention que le cas 55 → `panels/19_055.bin`).

| Case | Panneau | Rôle | Preuve |
|---|---|---|---|
| `0x58` (88) | `19_088` | écran d'infos / règles | `SidDivingInfo` via `00457c9c`, puis `006d9f74` → `006dd234` (quête `UP13SidDiving_T0`) → `006dd58c` (`TutorialsUP13_SidDiving_PopupNoToken`) |
| `0x59` (89) | `19_089` | écran de fin | `SidDivingResult` + `exit_section_SidDivingMinigame` |

Les deux ressources sont **présentes dans le cache** : `blobs/19_088.bin`
(1 804 octets) et `blobs/19_089.bin` (2 144 octets), en-tête `01 00 02 00`.
Aucune n'est dans `panels/` (seul `19_055.bin` y est, cas spécial de
`crates/reborn-import/src/main.rs`).

## 4. Clés `.LANG`

- Règles (`19_088`) : `Minigame_SidDivingInstructions1`,
  `Minigame_SidDivingInstructions2`, `MainHelp_Gameplay_SidDiving_Title`,
  `MainHelp_Gameplay_SidDiving_Content`.
- Fin (`19_089`) : `Minigame_SidDiving_ContinueText`,
  `Minigame_SidDiving_ContinueButton`, `Minigame_SidDiving_And`,
  `Minigame_SidDiving_NewRecord`, `Minigame_SidDiving_AcornAcquired`.
- Accès et libellés : `Minigame_SidDivingUnlockMessage`,
  `ElementName_Spe_UP13SidDiving`, `MainLevelDescSidDiving`,
  `MainLevelDescPirateShip`.
- Seules `Minigame_SidDiving_ContinueText` / `_ContinueButton` ont un xref dans
  le dump (`006dc8bc`, case 3 de `006dc4b8`). Les autres sont des littéraux du
  `.so` (bloc rodata) **sans xref décompilé** : la fonction qui les pose sur
  `19_089` manque au dump (U115).

## 5. Tutoriel `TutorialsUP13_SidDiving_*`

Sept popups : `Popup1` à `Popup6` plus `PopupNoToken`. Seule `PopupNoToken` a
un xref (`006dd58c`, branche « plus de tokens → partie gratuite », avec
`MainAcorn_Confirmation_Check/Text`, `MessageCashConfirmCancel/Yes`, sons
`sfx_ui_confirm` / `sfx_ui_denied`). L'ordre des six autres ne se déduit que
des textes (récolte du bateau → tokens → œuf à la mer → swipe → poissons à
pointes → grosses bulles) : aucun index codé n'est dans le dump
(`research/55-tutoriel.md` le notait déjà).

## 6. Ce que le client fait maintenant

Rien de plus que le lot précédent : le déblocage au niveau 11 passe par
l'écran de palier existant. Aucun panneau `19_088` / `19_089` n'est peint
tant que l'entrée du mini-jeu n'est pas décodée : le bateau n'est pas placé
dans la carte du client et aucun bouton n'est inventé (U114). Aucune
cinématique n'est inventée non plus, faute de source (les `Dialog_Pirate_*`
n'étant référencées nulle part).

## 7. Limites

- U114 : placement du bateau après déblocage et ouverture du mini-jeu par le
  clic sur le bâtiment.
- U115 : fonction (absente du dump) qui renseigne les fiches de `19_088` /
  `19_089` et mise en page des deux écrans.
- Le champ de jeu de Sid's Egg Rescue reste piloté par des réglages distants
  (`DivingObjectPrize`, `DivingObjectPool`, …) : aucune valeur chiffrée dans
  l'APK (voir [28](28-mini-jeux-dino.md) §5.4).
