# 279 — Onglet Amis : déclencheur, portes, ressources et limites

Troisième volet du lot « grands contenus ». Sources : dump
`~/tmp/reborn-exports/all.txt` (`tools/cases.py`), cache privé
`/var/tmp/reborn-p55.qVWSpREh` (`tables/21_018.bin`, `lang/22.pak_000.bin`,
`panels/`), APK possédé (`~/apks/iav_assets/assets/19`, hors dépôt). Aucun
contenu propriétaire n'est recopié ici : les clés `.LANG` sont citées par leur
nom, les textes ne sont pas reproduits.

## 1. Déblocage

`21_018` (paliers `MainLevel*`), ligne 1 : nom `SOCIAL`, clé de description
`MainLevelDescSocial`, catégorie `UI`, identifiants `501 / 359 / 382`, champ
niveau **6**, liste `(0, 1)`. C'est la valeur déjà lue par le client
(`parse_21_018().find(name == "SOCIAL").unlock_level()`).

`FUN_00526f88` (montée de niveau) compare `entry+0x84` (colonne niveau) au
niveau du joueur ; le lien exact table → drapeau n'est pas démontré par le
code : la porte réelle est le **bit 0** de `*(byte *)(*(long *)(ui + 0x4c0) +
0x2b0)` (lecture dans `004e590c`, et de nouveau dans `0053a674`).

## 2. Ouverture

| Étape | Adresse | Ce que fait la fonction |
|---|---|---|
| entrée du tiroir | `00493de0` | filtre tutoriel `006f7e3c(ui+0x3b8, 0, 0, 99)` puis appelle `004e590c` |
| porte + ouverture | `004e590c` | bit 0 du drapeau social **nul** → `sfx_ui_denied` puis message `006f36cc` avec `Android_Tutorial_Social_LockedInformation` ; sinon ouvre le panneau `0x10` (si le nœud `UP8_HomeTree3` a `+0x50 == 0`) puis `004a5b58(ui, 10)` |
| entrée en mode | `004a5b58` | `*(int *)(ui+0xd10) = 10`, `*(char *)(ui+0xd14) = 1` |

L'entrée du tiroir est l'élément `i = 99`, légende `MessageHUD_Tools_Social`
(« FRIENDS »), fiche 102 de `19_000` avec le cadenas `PADLOCK_FRAME` (frame
280). Le client la peint déjà (`hud.rs`, `ACTIONS`, `SOCIAL_LOCK_ROW`).

`0050be20` ouvre le panneau `0x19` à un seuil de niveau : c'est un cas voisin,
pas la carte des amis.

## 3. Ressource du panneau

Le mode `UI+0xd10 = 10` n'est pas un panneau de la pile : il est peint par
`0054de8c` (11 572 octets, **aucun appelant** dans le dump, donc dispatch par
table), `00543de4`, `00545104` et `0050d680`. Le seul panneau relié par les
chaînes est **P10 (`0x0a`)** (handler `563088`, cité par `research/64`) :
`panels/19_016.bin`. C'est une **hypothèse forte**, pas une preuve.

Le cache du propriétaire ne contient que `panels/19_055.bin`. Le pack 19 de
l'APK (`~/apks/iav_assets/assets/19`, AuroraX, 113 entrées, version 1) porte
`19_000` à `19_112` ; conventions confirmées :
`0x33 → 19_051`, `0x37 → 19_055`, `0x5e → 19_094`, `0x65 → 19_101`.
Extraction (écrit, hors dépôt) :

```bash
mkdir -p /tmp/p19 && cp ~/apks/iav_assets/assets/19 /tmp/p19/ \
  && python3 tools/aurora_extract.py /tmp/p19 /tmp/aurora19
```

## 4. Clés `.LANG` (22.pak_000, 13 784 clés)

- Titre et titres de fiches : `Network_WorldMap_Title` (« Friends Map »,
  aucune fonction du dump ne la cite), `Network_WorldMap_Friends`, `_Home`,
  `_Visit`, `_Invite`, `_Inbox`, `_Next`, `_Ellipsis`, `_MyColony`,
  `_PlayerLevel`, `_VisitFriends`, `_InviteFriends`, `_RandomNPC`,
  `_VisitNPC` (« Scrat's Nook »).
- Entrée du tiroir : `MessageHUD_Tools_Social`, `MessageHUD_Name`.
- Actions : `MessageVisitNeighbor`, `MessageInviteNeighbor`, `MessageSendGift`,
  `MessageAllFriendsGivenGift`, `Network_RemoveRandom`,
  `MessageSocialCurrency_NeedMore`, `MessageSocialCurrency_Info_WorldMap`.
- Aide et verrou : `MainHelp_Networking_Community_Title/_Content`,
  `MainLevelDescSocial`, `Android_Tutorial_Social_LockedInformation`,
  `TutorialsTutorial_Social_WorldMap`, `TutorialsTutorial_Quest_Visit_WorldMap_Button`,
  `TutorialsTutorial_Quest_Visit_Invite_Button`.

Adresses citantes relevées : `00543de4` (Home, VisitNPC, InviteFriends,
RandomNPC via `00457c9c`), `0050d680` (`Network_WorldMap_Ellipsis`),
`0054de8c` (`Network_WorldMap_Next`, `MessageSendGift`,
`MessageVisitNeighbor`, `Network_RemoveRandom`), `00545104`
(`MessageInviteNeighbor`), `004e590c`
(`Android_Tutorial_Social_LockedInformation`), `007b7e48`
(`MainHelp_Networking_Community_Title`).

## 5. Boutons décodés

| Action | Adresse | Contenu décodé |
|---|---|---|
| Visiter un ami | `0053a674` | `sfx_ui_open`, `0053a450(…, 1, 1)`, filtre `006f7e3c(ui+0x3b8, 0, 0x1d, 0x1d)`, puis `00748b14(ui, 10000)` si la clé `VisitFriend1` est vraie |
| Inviter | `00545104` | `MessageInviteNeighbor`, `Network_WorldMap_VisitNPC` |
| Envoyer un cadeau (tous) | `0063c7f8` | parcourt la liste d'amis `UI+0x508`, puis `MessageAllFriendsGivenGift` |
| Monnaie sociale | `004cdb20` | `MessageSocialCurrency_NeedMore` puis `MessageCashConfirmYes/Cancel` |
| Classement social | `0050d26c` | `postLeaderboardScore(0xc, …)` |
| Carte aléatoire, like, boîte de réception | — | **non décodé** (handlers `0054de8c` / `00543de4` non isolés comme fonctions) |

## 6. Ce que le client fait maintenant

- `hud.rs` : le cadenas de l'entrée Amis suit le **niveau courant**
  (`social_padlock(level, unlock)`, palier lu dans `21_018`) au lieu d'un état
  figé au chargement. Avant, le cadenas restait posé après la montée de
  niveau 6, contrairement à `FUN_00526f88` / `004e590c`.
- Le clic sur la ligne `SOCIAL_ROW` (99) reste consommé : quand le palier
  n'est pas atteint, la source refuse (son et message) ; une fois atteint, elle
  entre en mode `0x0a`. Ni le panneau des messages ni le widget du mode `0x0a`
  ne sont décodés, donc **aucun panneau n'est inventé** (U098, U099).
- Test déterministe sans cache : `le_cadenas_amis_tombe_au_niveau_du_palier_social`.

## 7. Limites

- U098 : ressource exacte du mode `0x0a` (`panels/19_016.bin` n'est qu'une
  hypothèse) et affectation des libellés aux fiches : le code qui les pose
  vit dans le bloc UI non décompilé.
- U099 : widget de message `006f36cc` sans portrait (refus « niveau
  insuffisant ») et son `sfx_ui_denied` : aucun widget équivalent côté client.
- Aucune capture de l'original du Friends Map n'a été comparée.
