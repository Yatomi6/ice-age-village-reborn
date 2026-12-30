# 135 — Rendre visible la quête ouverte après le second dialogue

Suite de [131](131-suite-dialogue-2.md). Adresses **Ghidra** du dump
`~/tmp/reborn-exports/all.txt`. Aucune capture, aucune valeur inventée : les
surfaces et les textes viennent du dump, de `21_003` et des `.LANG` du cache
local.

## 1. Ce qui est établi par la source

### `006ca48c` n'affiche rien

Le corps de `006ca48c` (748 octets, appelé par `006c9af0` et `006cd16c`) :

- inscrit la quête dans la liste active (`param_1 + 0x1f8`) et pose
  `+0x50 = 1`, `+0x52 = 0` ;
- **construit puis libère** le message `Quest_NewQuest` :
  `0072ea74(local_98, 00641c3c(), "Quest_NewQuest", 0, "")` suivi de
  `operator_delete` sans réemploi. `0072ea74` n'est qu'une lecture `.LANG`
  formatée (`0072ecd0` → `00735878` → `00735918`, `0072f62c`).
- **La clé `Quest_NewQuest` n'existe dans aucun des 16 paquets
  `22.pak_0xx.bin`** : la recherche de la chaîne `Quest_NewQuest` dans tout le
  cache ne rend rien. Ce n'est donc pas une bulle de tutoriel : le message ne
  produit ni texte ni drapeau visible.
- appelle `0068ebac` (insertion du `quest_id` dans un ensemble, puis
  `004b5f94` → `0084c514` / `event "IceAgeGLOT"`) : télémétrie, pas affichage ;
- appelle `006c96a8(manager, quête, 0)` puis `(manager, quête, 1)`, qui range
  la quête dans la liste `param_1 + 0x1c0` (compteur `+0x1d0`) et pose
  `+0x55 = 1`. Aucun lecteur de cette liste n'apparaît dans le chemin du HUD
  P0.

### Le panneau de quête est le panneau 8, non décodé

- `006ce6b0` (432 octets, **sans appelant détecté** : méthode virtuelle d'un
  panneau) parcourt trois emplacements (`uVar7` de 0 à 2) et appelle
  `006ce860(param_1, index, texte, quête, x, y)`.
- `006ce860` (6 412 octets) dessine une ligne de quête : nom, compteur
  `"%d"`, bouton `Quest_GoToBTN` (`0x51b`), report `Quest_SkipBTN` /
  `MainSkip`, et lit la feuille **8** (`004db290(UI, 8, 0xd|0xe|0x12…0x16, …)`,
  `00498b50`, `0053f910`, `0053f4d4` / `0053fc80` / `005433e8`).
- La feuille 8 existe dans le cache : `blobs/19_008.bin`, 23 fiches
  (identifiants 0, 1, 12, 13, 14, 49, 60, 81, 83, 102, 112, 113, 117, 120, 127,
  129, 130, 132, 133, 135, 136, 137, 145). **13 sprites distincts** (4, 66, 150, 171, 200, 202, 350, 423, 527, 600,
  620, 625, 682) restent à charger et à composer : peindre ce panneau est une tranche à part entière
  (aucune composition commune avec `19_000` du HUD P0).

### Les bulles `TutorialsTutorial_Quest_*` ne sont pas pilotées par le dump

- Les clés existent dans les 16 `.LANG`, par exemple
  `TutorialsTutorial_Quest_Breeding1_Expand_Button` (« Au boulot ! ») et
  `TutorialsTutorial_Quest_Breeding1_Breed_Menu_Button`.
- Le préfixe `TutorialsTutorial_` n'apparaît dans le dump que **7 fois**
  (`TutorialsTutorial_General_Shop_Category_*`, `..._General_HUD_Eye*`,
  `..._Social_VisitingNeighbor`, `..._3_Residence_Intro`) : aucune de ces clés
  de quête n'est citée par les 20 233 fonctions, et aucun fichier du cache
  hors `.LANG` ne les contient. Le script de tutoriel de quête qui porte ces
  clés n'est donc pas dans le dump.
- Le texte de la consigne du HUD P0 n'a qu'un seul écrivain, `006f6804`
  (`+0x80`, `+0x98`), appelé par `006f8570` / `006f85b0` : les objets d'étape
  du script de tutoriel. Sans script de quête décodé, on ne peut pas
  restituer cette clé-là.

### Seule surface de consigne disponible : le HUD P0, dont la visibilité
dépend déjà des quêtes

`005540c4` (branche du cas 0 de `006faf54`) : la visibilité de la bulle
(fiche 109) est arbitrée par `+0x98` du gestionnaire **et** par trois
recherches de quête, `006c7e08(00642de4(), "UP8_HomeTree1" | "2" | "3")`
(`005574a0`–`00557570`) : si l'une d'elles est active, les fiches 109 et 110
sont masquées. La consigne du HUD est donc bien l'endroit où l'original
arbitre la visibilité par les quêtes ; c'est la seule surface de consigne
décodée pour la tranche 1.

## 2. Ce que le client peint maintenant

| Élément | Source |
|---|---|
| surface | HUD P0 (19_000) : portrait 107, bulle 109, bouton 110, texte 113 (`005540c4`, `00578600`, `005c4bf0`, research/79) |
| texte | `21_003` champ `loc_hint` de la quête ouverte — `Quest_Hint_Breeding1` |
| repli | `wrap` sur la largeur de la fiche 113 (`444`), frame 109 = 99 pour moins de deux lignes, 98 sinon (`005540c4`) |
| flèche | animation 52 de la table `01673110` (objet cible nul, direction 1), celle du pas 0 |
| cible de la flèche | fiche 52 = onglet des quêtes du HUD, libellé `.LANG` `MessageHUD_Quest` (« GOALS » / « OBJECTIFS »), point de visée `pos(52) − (0, 50)` (même règle Y que le pas 0 sur la fiche 79, `006f8860`) |
| instant | après `006c57b8` (`release_exit`, avant `004e7784`) et après la septième réplique du second dialogue (`SecondDialogue::Done`) |

Le titre de la quête (`loc_title`) n'est pas écrit : c'est le texte de la ligne
du panneau 8 (`006ce860`), non décodé. `loc_end` non plus.

## 3. Vérifications faites

- Table réelle `21_003` du cache local (test jetable, non gardé) :
  `unlocked_quests(defs, 2, &[])` rend **exactement** `["Breeding1"]`, de
  `loc_hint = "Quest_Hint_Breeding1"` ; à niveau 1, la liste est **vide**.
- Géométrie : fiche 113 du `19_000` = largeur `444`, fiche 52 en `(60, 587)`,
  fiche 79 en `899` (repère 960 × 640), fiche 109 = bulle `202`.
- Ordre des appels inchangé : `close_panel(0xb)` → `006c57b8` (quêtes) →
  `004e7784` (second dialogue), comme `004d1858`.
- `cargo test --locked -p reborn-app quest` : 3 tests (clé `loc_hint`, frame de
  bulle, cible de la flèche). `cargo test --locked -p reborn-core --lib
  tutorial` : 9 tests.

## 4. Reste ouvert (U038)

- Composition du panneau de quête 8 (`19_008`, 23 fiches) et de sa ligne
  (`006ce860`), donc le nom de la quête et le bouton `Quest_GoToBTN`.
- Script de tutoriel des quêtes (`TutorialsTutorial_Quest_*`) : aucune source
  dans le dump, aucune clé citée par le code.
- `+0x50`, `+0x52`, `+0x55` et la liste `+0x1c0` de la quête : lecteurs
  inconnus.
- La barre supérieure et la colonne d'actions du HUD complet (U005/U029).
