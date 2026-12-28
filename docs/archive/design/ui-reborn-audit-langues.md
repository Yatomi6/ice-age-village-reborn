# Audit des libellés d'interface du client Reborn (R17)

Relevé du 26 décembre 2026 (tâche R17, branche
`agent/audit-libelles-client`). Cet audit mesure l'écart entre **ce que le
client Rust affiche réellement** et l'inventaire `.LANG` de
[`ui-reborn-libelles.md`](ui-reborn-libelles.md) (R13).

- Outil : `tools/audit_ui_lang.py` (supprimé avec l'interface inventée à l'étape 0)
  (stdlib uniquement), tests synthétiques
  `tools/test_infra_audit_ui.py` (supprimé à l'étape 0).
- Périmètre scanné : `crates/reborn-app/src/*.rs` (10 fichiers au 26/12/2026,
  y compris `menu.rs`, `progress.rs`, `transaction.rs`, `diagnostics.rs`).
- Aucune liste d'écrans n'est figée : les regroupements « écran » sont les
  fonctions englobantes, tout `*.rs` présent est lu (C10 `ui_shop.rs` sera
  repris automatiquement après intégration).
- **Aucune clé ni valeur de gameplay inventée** : les clés citées sont soit
  extraites du code, soit issues de l'inventaire R13 ; aucun texte `.LANG`
  n'est recopié ici.

## 1. Méthode, provenance et confiance

| Élément | Valeur | Provenance | Confiance |
|---|---|---|---|
| Scanner Rust | machine à états (chaînes, `r#""#`, caractères, commentaires) + masque pour l'analyse de contexte | `tools/audit_ui_lang.py` | élevée (29 tests synthétiques) |
| Position de clé | `label(lang, CLE, repli)`, `local(CLE)`, `localized(lang, CLE)`, `draw_localized(..., CLE, ...)` | code client | élevée |
| Repli codé en dur | 3ᵉ argument de `label`, argument de `.unwrap_or(...)` | code client | élevée |
| Clé par forme | `Clé_Suffixe` (underscore + minuscule) ; PascalCase composé seulement en branche `match` ou tableau de libellés | heuristique | moyenne |
| Croisement cache | `22.pak_000.bin` (EN) / `22.pak_001.bin` (FR) via `tools/ui_reborn_labels.py` | cache local hors dépôt | élevée (lecture directe) |
| Rattachement clé → écran | fonction englobante du code | code client | élevée (ici, contrairement à R13) |

## 2. Comptages

Synthèse (hors modules de test) :

| Métrique | Occurrences | Distinctes |
|---|---|---|
| Littéraux scannés | 660 | — |
| Clés `.LANG` | 87 | 55 |
| Chaînes codées en dur (total) | 331 | 271 |
| — affichables (`ui`) | 209 | 169 |
| — journal / diagnostic (`journal`) | 61 | — |
| — chemins et noms de fichiers (`chemin`) | 61 | — |
| Identifiants techniques (commandes, sons, constantes) | 187 | — |
| Jetons (`?`, `—`, `{:.0} %`, `%s`…) | 55 | — |
| Littéraux dans `#[cfg(test)]` | 283 | — |

Par fichier :

| Fichier | Clés | À localiser | dont `ui` | dont `journal` | dont `chemin` | Identifiants | Jetons | Tests |
|---|---|---|---|---|---|---|---|---|
| `main.rs` | 53 | 234 | 143 | 55 | 36 | 128 | 32 | 194 |
| `scene_ui.rs` | 24 | 46 | 46 | 0 | 0 | 45 | 8 | 25 |
| `ui_reborn.rs` | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| `menu.rs` | 0 | 11 | 6 | 0 | 5 | 2 | 5 | 6 |
| `transaction.rs` | 0 | 19 | 7 | 0 | 12 | 0 | 1 | 22 |
| `diagnostics.rs` | 0 | 7 | 6 | 1 | 0 | 10 | 6 | 0 |
| `textures.rs` | 0 | 6 | 0 | 0 | 6 | 0 | 2 | 6 |
| `progress.rs` | 0 | 5 | 1 | 2 | 2 | 0 | 0 | 6 |
| `mods.rs` | 0 | 3 | 0 | 3 | 0 | 1 | 1 | 4 |
| `mutations.rs` | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |

Répartition par écran (fonctions les plus chargées) :

| Écran / fonction | Clés | À localiser | dont `ui` |
|---|---|---|---|
| `main::main` | 8 | 95 | 41 |
| `scene_ui::layout` | 0 | 30 | 30 |
| `main::draw_shop_panel` | 7 | 10 | 10 |
| `main::draw_nursery_panel` | 10 | 9 | 9 |
| `main::shop_price` | 9 | 9 | 9 |
| `main::draw_completion` | 7 | 8 | 8 |
| `main::draw_collections_panel` | 4 | 8 | 8 |
| `scene_ui::draw_page` | 7 | 16 | 16 |
| `scene_ui::caption` | 17 | 0 | 0 |
| `ui_reborn::draw_hud` | 10 | 0 | 0 |

Deux constats structurants :

1. **Le HUD (`ui_reborn.rs`) n'a aucune chaîne en dur** : 10 clés `.LANG`
   passées par `localized(...)`, 0 repli.
2. **`scene_ui.rs` est le principal gisement** : 30 libellés de boutons
   codés en dur dans `layout()` (repli affiché par `caption()` quand aucune
   clé n'est associée à l'action) et 16 dans `draw_page()`.

## 3. Clés `.LANG` utilisées par le client

- **55 clés distinctes**, **87 occurrences**, toutes **présentes et non vides**
  en EN et FR dans le cache local (0 `missing`, 0 `empty`).
- Familles dominantes : `MessageBreedingMenu_*` (11 clés),
  `Mainstore_category_*` (9), `MessageHUD_*` (5), `MessageCollection*` (7),
  `MainHelp_Resources_*` (3), `Quest_*` (2).
- `scene_ui::caption` associe 17 clés aux actions de navigation
  (`MainResume`, `MainHelp_Button_Back`, `MainHelp`, `MainOptions`,
  `MessageHUD_Tools_Shop`, `MessageHUD_Quest`, `MessageBreedingMenu_Title`,
  `MessageCollection_Title`, `MessageVillageStatus_Title`, `VIP_Title_VIP`,
  `MessageHUD_Tools_Menu`, `MainButtonPrevious`, `Network_WorldMap_Next`,
  `MainSounds`, `MainLanguage`, `MainMiscBuy`, `Quest_AcceptBTN`).
- **Clés composées à l'exécution**, non vérifiables statiquement par l'outil :
  `Quest_Task_{t}` (`main.rs`), `VIP_LEVEL_{level}` (`menu.rs`),
  `MainHelp_<suffixe>_Title` (`menu.rs`, catégories d'aide lues par préfixe).
  Leur existence dépend des tables du cache local, pas du code.

## 4. Chaînes codées en dur restantes

### 4.1 À localiser — textes affichables (209 occurrences, 169 distinctes)

Classement par nature (le détail ligne à ligne est produit par l'outil) :

| Famille | Exemples (texte client, pas un texte `.LANG`) | Où |
|---|---|---|
| Libellés de boutons de navigation | `Retour`, `Valider`, `Details`, `Choisir`, `Succes`, `Evenements`, `Aide`, `Options`, `Boutique`, `Quetes`, `Nurserie`, `Collections`, `Mini-jeux`, `Village`, `Deblocages`, `Langue`, `Son`, `Info`, `Cat. +`, `Cat. -`, `Prec.`, `Suiv.` | `scene_ui::layout` |
| Titres et corps de panneaux | `BOUTIQUE`, `OBJECTIFS`, `NURSERIE`, `COLLECTIONS`, `MINI-JEUX`, `DEBLOCAGES`, `FELICITATIONS !`, `RECOMPENSES !`, `Succès` | `main::draw_*_panel`, `draw_completion` |
| Messages d'état / refus | `Solde insuffisant`, `Placement impossible`, `Indisponible`, `Condition non remplie`, `Item non debloque`, `Aucune famille disponible`, `Avantages indisponibles`, `verrouille (niveau {})`, `verrouille: niveau {required} requis (vous: {current})`, `verrouille: quete {q} requise` | `attempt_buy`, `unlock_refusal_text`, `draw_vip`, `main` |
| Compteurs et résumés | `Niveau {}    XP {}`, `Pieces : {}    Glands : {}`, `Objets : {}    Succes : {} / {}`, `Niv {}  XP {}/{} ({} restant{})`, `+{} / {}s`, `{} {} coins + {} {}` | `scene_ui::draw_page`, `xp_summary`, `draw_shop_panel` |
| Aide et tutoriel clavier | `[R6] fleches: onglet/objet  Entree x2: acheter  I: info  Echap: retour`, `Entree / Espace: continuer`, `Entree ou clic ici pour reessayer`, `Tap the screen to continue`, `Loading...` | `main`, `scene_ui` |
| Mini-jeux | `Kung Fu Scrat`, `Sid's Egg Rescue`, `PAUSED`, `Mode entrainement (aucune recompense chiffree decodee)`, `  NOUVEAU RECORD`, `1: Kung Fu Scrat   2: Sid's Egg Rescue   M/Echap: fermer` | `main` |
| Superpositions de développement | `ATLAS [...]`, `SPRITE [...]`, `[F2] panel=...`, `WORLD  (start.data not found in cache/amz)`, `MAP fallback: ...`, `Measuring frame times...` | `main` |
| Divers | `Ice Age Village`, `Ice Age Village: Reborn — atlas viewer`, `Français`, `English`, `Sauvegarde OK`, `Echec sauvegarde`, `Aucune famille disponible` | `main` |

Note : les libellés `Préc.`/`Suiv.`/`Valider` de `scene_ui::layout` ne sont
visibles que lorsque `caption()` ne trouve **aucune** clé pour l'action
(ou que la clé existe mais est vide). Ils constituent donc un repli français
en dur dans un client cible Linux/Android multilingue.

### 4.2 À localiser — journaux et diagnostics (61 occurrences)

Messages `event!(niveau, ...)`, `log(...)`, `format!` de trace
(`shop buy: {}`, `audio: ...`, `save loaded: {}`, `progression L2: ...`).
Ils ne s'affichent pas dans l'interface mais restent en français ou en
anglais mélangés ; leur traduction n'est pas prioritaire (hors 1:1).

### 4.3 À localiser — chemins techniques (61 occurrences)

Noms de fichiers et de tables (`tables/21_018.bin`, `iav-cache`,
`IceAgePlayerVO`, `{archive}.pak_{slot}.bin`, `title-logo.png`,
`20.split_{:04}`). Ce sont des **identifiants de format**, pas des
libellés : à laisser tels quels (le classement `chemin` les sépare des
textes affichables).

### 4.4 Identifiants techniques (187 occurrences)

- Identifiants d'actions de scène : `prev`, `next`, `left`, `right`,
  `confirm`, `info`, `mute`, `language`, `zoom_in`, `zoom_out`, `fullscreen`,
  `game1`, `game2`, `unlocks`, `minus`, `plus`.
- Sons : `sfx_ui_open`, `sfx_ui_denied`, `sfx_shop_object_buy`, …
- Constantes de tables : `DINO_WORLD`, `DINO_WORLD_UNLOCK`, `KUNG_FU_SCRAT`.
- Noms de banques audio : `MUSIC`, `AMB`, `UI`, `ANIMAL`, `OBJECT`, `NPC`,
  `MC`, `DEFAULT`.

Aucune de ces chaînes ne doit être localisée.

### 4.5 Jetons (55 occurrences)

`?`, `—`, `-`, `+`, `%s`, `{:.0} %`, `0 %`, `[verrou]`, `[x]`, `#{} …`.
Placeholders d'affichage : à conserver, éventuellement remplacés par une clé
`MessageQuestionMark` / `MainMisc*` quand elle existe.

## 5. Écarts avec `docs/design/ui-reborn-libelles.md` (R13)

L'inventaire R13 liste **303 clés** sur **10 écrans**. Le code en utilise
**55**, dont :

- **16 clés utilisées par le code et absentes de l'inventaire R13** (donc
  non rattachées à un écran par R13) :

  | Clé | Usage dans le code |
  |---|---|
  | `Achievement_Popup_Complete` | tuile d'action du HUD (`ui_reborn::draw_hud`), `main::draw_completion` |
  | `MainButtonPrevious` | `scene_ui::caption` (commande `prev`) |
  | `MainContinue` | `scene_ui::intro` (écran titre) |
  | `MainHelp_Button_Back` | `scene_ui::caption` (retour depuis l'aide) |
  | `MainHelp_Resources_Coins_Title` | `main::quest_detail`, `shop_price` |
  | `MainHelp_Resources_Cash_Title` | `main::quest_detail`, `shop_price`, `draw_collections_panel` |
  | `MainHelp_Resources_Reputation_Title` | `main` |
  | `MainMiscLoading` | `main::main` (écran de chargement) |
  | `MainMiscTapToCont` | `scene_ui::intro`, `main` |
  | `MainSounds` | `scene_ui::caption`, `draw_page` (options) |
  | `MessageCollectionItemLocked` | `main::draw_shop_panel` (4 occurrences) |
  | `MessageCollection_Title` | `scene_ui::caption`, `main::draw_collections_panel` |
  | `MessageCoppa_Confirm` | `main::draw_shop_panel`, confirmation d'achat |
  | `MessageQuestionMark` | `main::missing_name_label` |
  | `Quest_Reward` | `main::quest_detail` |
  | `SNS_Game_Title` | `main::main` (écran titre) |

  Toutes existent dans les blobs EN/FR du cache local (statut `ok`).

- **264 clés de l'inventaire R13 encore inutilisées** par le code : elles
  correspondent aux écrans non encore construits (C5 pause/options, C6
  VIP/IAP, C7 statut/social, C11 nurserie, C12 carte, C13 mini-jeux, C14
  quêtes/dialogues, C15 tutoriel, C16 animations). C'est attendu : R13 est
  une **spécification**, pas un état d'implémentation.

- **Rattachement écran** : R13 rattache les clés par déduction (libellé +
  capture), l'audit les rattache par **fonction Rust**. Les deux grilles ne
  se recouvrent pas (ex. `MainHelp_Resources_*` est classé « pause/options »
  dans R13, utilisé par la boutique et les quêtes dans le code).

- **R13 §4 « à confirmer »** reste ouvert : compteur `%d/%d Unlocked`
  (composé côté UI, aucune clé dédiée), compteur `N / M` des objectifs,
  `IOS_IAPL_RealMoney` pour la cible Linux/Android, « xN » de l'inventaire.

- **Nouvelles clés à ajouter à R13** : aucune. Les 16 clés manquantes sont
  déjà dans les blobs ; c'est l'inventaire R13 qui doit être complété, pas
  le vocabulaire.

## 6. Recommandations par tâche

Règle commune : le repli français d'un `label(lang, CLE, repli)` ne doit
**jamais** atteindre l'écran ; il sert uniquement de filet en cas de clé
absente. Toute nouvelle chaîne affichable doit passer par une clé `.LANG`
existante (vérifiée dans le cache), jamais par un littéral.

| Tâche | Écran | Chaînes en dur à traiter | Clés `.LANG` à câbler |
|---|---|---|---|
| **C5** | Pause, options, langue, aide, crédits | `scene_ui::layout` (boutons), `scene_ui::draw_page` (`Aide`, `Options`, `Son`, `Langue`, `{}    {volume}`, `0 %`) | `MainIGM`, `MainResume`, `MainOptions`, `MainSettings`, `MainSound`, `MainMusic`, `MainLanguage`, `MainHelp`, `MainAbout`, `MainCredits_Title`, `MainOnLabel`/`MainOffLabel`, `MainHelp_Button_Back` |
| **C6** | VIP, IAP, bonus quotidien, événements | `Avantages indisponibles`, `VIP`, `Evenements`, `-`/`—` | `VIP_Title_VIP`, `VIP_Title_The`, `VIP_Title_Club`, `VIP_Level_*`, `VIP_Benefit_*`, `MessageIAP_*` |
| **C7** | Statut du village, nom du village, social | `Village`, `Niveau {}    XP {}`, `Pieces : {}    Glands : {}`, `Objets : {}    Succes : {} / {}` | `MessageVillageStatus_*`, `MessageHUD_Name`, `Network_WorldMap_*` |
| **C11** | Nurserie | `NURSERIE`, `Familles completes`, `Familles disponibles`, `Obtenir un bebe`, `Dedbloquer`, `Finir vite`, `Aucune famille disponible` (tous en repli de `label`, donc déjà couverts par les clés) | déjà câblées : `MessageBreedingMenu_*` (11) |
| **C12** | Carte du monde, voisins, social | libellés de transport `Prec.`/`Suiv.` | `Network_WorldMap_*`, `MessageFriend*` |
| **C13** | Mini-jeux | `MINI-JEUX`, `Kung Fu Scrat`, `Sid's Egg Rescue`, `PAUSED`, `Mode entrainement (...)`, `  NOUVEAU RECORD`, aides clavier `Espace: ...` | `Minigame_*` (31 clés R13) |
| **C14** | Quêtes, dialogues, popups | `OBJECTIFS`, `Quête`, `Terminer : {}`, `Niveau {} requis`, `Condition non remplie`, `verrouille: ...`, `condition non decodee (mode {m})`, `condition invalide ({v})` | `Quest_AcceptBTN`, `Quest_GoToBTN`, `Quest_SkipBTN`, `Quest_Reward`, `Quest_Task_{t}`, `MessageLevelUp*` |
| **C15** | Tutoriel de première partie | `Entree / Espace: continuer`, `Entree ou clic ici pour reessayer`, `Tap the screen to continue`, `Loading...` | `MainSkipTut`, `TutorialsTutorial_*`, `MainMiscLoading` |
| **C16** | Animations de déblocage | `NIVEAU {} !`, `NIVEAU {cur_level} !`, `  +{} pieces (VIP {}%, bonus {}%)`, `Ta collection %s est complete !`, `  NOUVEAU RECORD` | `MessageLevelUp*`, `MessageFamilyComplete_*`, `MessageCollectionComplete_*` |

Recommandations transverses :

1. **Ajouter les 16 clés manquantes à [`ui-reborn-libelles.md`](ui-reborn-libelles.md)**
   (section 5 de ce document) pour que la spécification couvre tout le code
   livré.
2. **Remplacer les replis de `scene_ui::layout`** par des clés ou par une
   chaîne vide : aujourd'hui 30 libellés français sont visibles dès qu'une
   action n'a pas de clé dans `caption()`.
3. **Séparer les superpositions de développement** (`[R6]`, `[F2]`, `ATLAS`,
   `SPRITE`, `WORLD`, `MAP fallback`) derrière un drapeau de debug pour
   qu'elles ne soient pas comptées comme libellés d'interface.
4. **Vérifier en CI** avec l'outil : `--strict` échoue si une clé manque ou
   si une chaîne `ui` apparaît (le seuil peut être gelé au nombre courant
   pendant la migration).
5. **Ne pas localiser** les 187 identifiants ni les 61 chemins : les
   conserver tels quels.

## 7. Limites

- Le classement repose sur des **heuristiques** : une clé `.LANG` sans
  underscore et hors position d'appel connue (ex. construite par `format!`)
  n'est pas détectée ; une constante en majuscules est classée identifiant.
- Les clés **composées à l'exécution** (`Quest_Task_{t}`, `VIP_LEVEL_{}`,
  `MainHelp_*_Title`) ne sont pas vérifiées par l'outil : leur existence
  dépend des tables du cache.
- `detail` (`ui`/`journal`/`chemin`) est déduit du nom de l'appel et de la
  forme du littéral : quelques fragments de chemins restent classés `ui`.
- L'audit mesure le **code**, pas le rendu : il ne dit pas si un libellé
  tient dans son cadre ni s'il est réellement dessiné.
- Les sorties complètes de l'outil contiennent des libellés du client et,
  avec `--lang-dir`, des textes `.LANG` : elles restent locales et ne doivent
  pas être committées.

## 8. Reproduire

```bash
# audit complet sur le code (aucun cache requis)
python3 tools/audit_ui_lang.py --md /tmp/r17-audit.md --json /tmp/r17-audit.json

# croisement avec le cache local (lecture seule, hors dépôt)
python3 tools/audit_ui_lang.py --lang-dir ~/iav-cache/lang --json /tmp/r17-audit.json

# code retour 1 si clé absente/vide ou chaîne affichable codée en dur
python3 tools/audit_ui_lang.py --lang-dir ~/iav-cache/lang --strict

# arborescence synthétique (tests, CI)
python3 tools/audit_ui_lang.py --root /tmp/fake-repo --lang-dir /tmp/fake-lang

# tests synthétiques, sans cache réel
bash tools/agent.sh env python3 -m unittest tools/test_infra_audit_ui.py
```

Codes retour : `0` succès, `1` problème détecté avec `--strict`,
`2` sources ou blobs `.LANG` introuvables.
