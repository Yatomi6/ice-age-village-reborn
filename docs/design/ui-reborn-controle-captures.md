# Contrôle visuel captures ↔ écrans UI Reborn (R20)

Matrice de contrôle qui relie les **28 captures originales** (hors dépôt,
lecture seule) aux écrans de l'UI Reborn, et sert de support à **C17** (refonte
visuelle) et **V13** (validation).

- Outil : `tools/ui_capture_matrix.py` (Python 3 standard uniquement).
- Tests : `tools/test_infra_capture_matrix.py` (fichiers factices dans un
  dossier temporaire privé, jamais le dossier réel).
- Captures : `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`
  (28 PNG, 1168 × 730, hors dépôt, **aucune image copiée dans Git**).
- Références : [`inventaire-captures.md`](inventaire-captures.md) (R12),
  [`ui-reborn-ecrans.md`](ui-reborn-ecrans.md) (R14),
  [`ui-reborn-libelles.md`](ui-reborn-libelles.md) (R13/R18),
  [`../joueur.md`](../joueur.md) (raccourcis), code client
  `crates/reborn-app/src/*.rs` lu au 27 décembre 2026.

## 0. Commandes et résultat courant

```sh
python3 tools/ui_capture_matrix.py                     # matrice Markdown sur stdout
python3 tools/ui_capture_matrix.py --strict            # code 1 si écart de compte
python3 tools/ui_capture_matrix.py --md /tmp/matrice.md --json /tmp/matrice.json
python3 tools/ui_capture_matrix.py --list-captures     # les 28 captures attendues
python3 -m unittest discover -s tools -p 'test_infra_capture_matrix.py'
```

État vérifié le 27 décembre 2026 sur le dossier local hors dépôt :
**28/28 PNG appariés**, 0 manquante, 0 en trop, 0 nom inattendu. L'outil ne lit
ni ne décode aucune image : il liste le dossier et compare les noms aux 28
fichiers attendus (liste stable dérivée de `inventaire-captures.md`).

Répartition des statuts de couverture (code au 27 décembre 2026, avant
intégration de C17 et C15) :

- **9 captures couvertes**, **12 partielles**, **7 non couvertes**,
  **0 à confirmer** parmi les 28 PNG (toutes sont visibles sur image fixe).
- **11 entrées hors captures** (options, succès, carte, tutoriel, survol…),
  dont 3 non couvertes et 8 à confirmer.

## 1. Matrice des 28 captures

| # | Heure | Écran | Famille | Module Reborn actuel | Raccourcis (`docs/joueur.md`) | États / variantes | Familles `.LANG` | Statut |
|---|---|---|---|---|---|---|---|---|
| 1 | 22:03:58 | Village (hiver, neige) | HUD / village | `ui_reborn::draw_hud`, `main.rs (scène)` | Clic gauche, clic droit+glisser, molette, F, flèches, C, X, Z, S, P, G, N, O, K, L, M, Échap | HUD complet (neige), badge GOALS 6, STUFF | MessageHUD_*, MessageContextButton*, Achievement_Popup_Complete | partiel |
| 2 | 22:04:17 | Village + fiche de bâtiment | Village / popup contexte | `aucun` | Clic gauche (sélection), X, Z | popup « Longdan Tiger » (Get Companion 70, Move 5,312, Put Away) | MessageContextButtonMove, MessageContextButtonPutAway, MessageContextButtonBuy | non couvert |
| 3 | 22:04:38 | Village + tiroir latéral gauche | Village / navigation | `aucun (tiroir)`, `ui_reborn::draw_hud` | Clic gauche, C | tiroir 5 icônes (bâtiment, gland, pomme, plante, mammouth) + GOALS | MessageHUD_*, MessageHUD_Tools_* | non couvert |
| 4 | 22:04:41 | Popup quête « GLORIOUS FOOD » | Dialogue / quête | `ui_quests::draw_flow (QuestFlow::Objective)` | Entrée/Espace avancer, Échap fermer | panneau bleu, ligne « 10 / 400 », bouton Skip | Quest_SkipBTN, Quest_Task_*, MessageHUD_Quest | partiel |
| 5 | 22:04:52 | Village (hiver) | HUD / village | `ui_reborn::draw_hud`, `main.rs (scène)` | Clic gauche, clic droit+glisser, molette, F, flèches, C, X, Z, S, P, G, N, O, K, L, M, Échap | variante du HUD sans tiroir latéral | MessageHUD_*, Achievement_Popup_Complete | partiel |
| 6 | 22:04:58 | STUFF → nouvel onglet | Boutique STUFF | `ui_shop::draw_shop`, `ui_shop::draw_store_tabs` | P (ouvrir/fermer), ←/→ catégorie, ↑/↓ objet, I fiche, Entrée acheter, Échap fermer, molette | onglet actif orange, « 104/104 Unlocked », 2 fiches | Mainstore_category_*, Market* | couvert |
| 7 | 22:05:02 | STUFF → Decorations | Boutique STUFF | `ui_shop::draw_shop`, `ui_shop::draw_store_tabs` | P (ouvrir/fermer), ←/→ catégorie, ↑/↓ objet, I fiche, Entrée acheter, Échap fermer, molette | onglet Decorations actif, « 92/96 Unlocked » | Mainstore_category_decoration, Market* | couvert |
| 8 | 22:05:11 | STUFF → Friends (grille) | Boutique STUFF | `ui_shop::draw_shop` | P (ouvrir/fermer), ←/→ catégorie, ↑/↓ objet, I fiche, Entrée acheter, Échap fermer, molette | onglet Friends actif, grille 3×2, cœur comme monnaie | Mainstore_category_social, MarketBuyWithHearts | partiel |
| 9 | 22:05:35 | STUFF → Animals (grille) | Boutique STUFF | `ui_shop::draw_shop` | P (ouvrir/fermer), ←/→ catégorie, ↑/↓ objet, I fiche, Entrée acheter, Échap fermer, molette | onglet Animals actif, grille 3×2, prix gland (marron) ou pièce (or) | Mainstore_category_animals, Market* | couvert |
| 10 | 22:05:46 | Nurserie — 3 nids | Nurserie | `ui_nursery::draw_nursery` | N (ouvrir/fermer), ←/→ emplacement, Entrée action, Échap fermer, molette | 3 nids EMPTY NEST / verrouillés, pied « Families Completed 1 / Available 4 » | MessageBreedingMenu_*, MarketHatch_* | partiel |
| 11 | 22:05:51 | Nurserie — 2 nids vides + 1 verrouillé | Nurserie | `ui_nursery::draw_nursery` | N (ouvrir/fermer), ←/→ emplacement, Entrée action, Échap fermer, molette | badges violets sur les nids, 2 « Get a Baby » + 1 « Unlock » | MessageBreedingMenu_*, MarketHatch_* | partiel |
| 12 | 22:06:08 | Nurserie — œuf en cours | Nurserie | `ui_nursery::draw_nursery` | N (ouvrir/fermer), ←/→ emplacement, Entrée action, Échap fermer, molette | carte LONGDAN TIGER, œuf, compte à rebours, « Instant Finish » | MessageBreedingMenu_UntilRdy, MessageBreedingMenu_Instant | couvert |
| 13 | 22:06:12 | Nurserie — bébé prêt | Nurserie | `ui_nursery::draw_nursery` | N (ouvrir/fermer), ←/→ emplacement, Entrée action, Échap fermer, molette | message « before leaving », compte à rebours, « Get a Baby » | MarketHatch_BeforeLost, MessageBreedingMenu_Families | couvert |
| 14 | 22:06:15 | Mini-jeu d'éclosion | Mini-jeu | `aucun (terrain générique ui_minigames::draw_play)` | — | 3 œufs dans un nid, barre de progression en bas (bleu clair) | Minigame_* | non couvert |
| 15 | 22:06:42 | Inventaire (onglet INVENTORY) | Inventaire | `ui_shop::draw_collections (StoreTab::Inventory)` | O (ouvrir/fermer), ↑/↓ collection, Entrée ouvrir, Échap fermer | onglet INVENTORY actif, grille, quantités « xN », bouton « Place » | MessageInventory_Title, MainLottery_Button_Place | couvert |
| 16 | 22:06:45 | Collections (onglet COLLECTIONS) | Collections | `ui_shop::draw_collections (StoreTab::Collections)` | O (ouvrir/fermer), ↑/↓ collection, Entrée ouvrir, Échap fermer | onglet COLLECTIONS actif, coche verte, prix, barre « Reward » | MessageCollection_Title, MarketCollectionReward_Reward, Collection_Collect_* | couvert |
| 17 | 22:07:13 | VIP — Platinum | VIP | `scene_ui::draw_page (Panel::Vip)` | V (ouvrir/fermer), Échap | médaillon VIP, bandeau doré, liste d'avantages | VIP_* | partiel |
| 18 | 22:07:22 | Boutique pièces (IAP) | Boutique monnaie | `aucun (C6 en attente)` | — | onglet « Costs real money », grille 3×2 de coffres, boutons « FREE » | MessageIAP_*, IOS_IAPL_RealMoney | non couvert |
| 19 | 22:07:25 | Boutique glands (IAP) | Boutique monnaie | `aucun (C6 en attente)` | — | même gabarit que #18 avec des glands, solde en haut à droite | MessageIAP_*, IOS_IAPL_RealMoney | non couvert |
| 20 | 22:07:53 | Écran de chargement | Chargement | `main.rs (phase Screen::Loading)`, `scene_ui::intro` | Entrée ou Espace (écarte le chargement) | illustration jungle, bandeau de tip vert, barre de progression | MainMiscLoading, MainMiscTapToCont | partiel |
| 21 | 22:08:04 | Village (jungle/savane) | HUD / village | `ui_reborn::draw_hud`, `main.rs (scène)` | Clic gauche, clic droit+glisser, molette, F, flèches, C, X, Z, S, P, G, N, O, K, L, M, Échap | même HUD sur un biome différent (jungle) | MessageHUD_*, Achievement_Popup_Complete | partiel |
| 22 | 22:09:34 | Dialogue « CRYSTALS ARE A MOTH'S BEST FRIEND » (étape 1) | Dialogue / quête | `ui_quests::draw_flow (QuestFlow::Intro)` | Entrée/Espace avancer, Échap fermer | panneau vert citron, personnage, bouton « Let's Go » | Quest_Intro_*, Quest_AcceptBTN | couvert |
| 23 | 22:09:36 | Même dialogue (étape 2) | Dialogue / quête | `ui_quests::draw_flow (QuestFlow::Objective)` | Entrée/Espace avancer, Échap fermer | en-tête vert, bandeau « 1 / 2 », « Go There! », « Skip for 3 » | Quest_GoToBTN, Quest_SkipBTN | partiel |
| 24 | 22:09:41 | Confirmation | Modale de confirmation | `ui_quests::draw_flow (QuestFlow::Destination)` | Entrée/Espace = oui, Échap = non | petit panneau vert, « Not Now » et « Yes » | MessageToIceWorld, MessageToDinoWorld | couvert |
| 25 | 22:09:45 | Écran de chargement (glace) | Chargement | `main.rs (phase Screen::Loading)`, `scene_ui::intro` | Entrée ou Espace (écarte le chargement) | illustration glacier, bandeau de tip bleu, barre de progression | MainMiscLoading, MainMiscTapToCont | partiel |
| 26 | 22:10:03 | Village + popup jeu « Kung Fu Scrat » | Village / popup contexte | `aucun (popup contexte)` | M (ouvre le menu des mini-jeux) | bouton « Play game! », « Move » (1), « Put Away » (17:59:57) | MessageContextButtonMinigameKungFuScrat, MessageContextButtonMove, MessageContextButtonPutAway | non couvert |
| 27 | 22:10:06 | Menu mini-jeu | Mini-jeu | `ui_minigames::draw_menu` | M (ouvrir/fermer), 1 Kung Fu Scrat, 2 Sid's Egg Rescue, Échap/M quitter | « SLICE PIRANHAS! » / « AVOID SPIKY FISH! », aperçu, Practice, Play for 1 ticket | Minigame_KungFuScrat_* | partiel |
| 28 | 22:10:19 | Carte du monde | Carte du monde | `aucun (C12 en attente)` | — | océan, îles, boutons-ruchers nommés, HUD simplifié | Network_WorldMap_*, MessageFriend* | non couvert |

### Notes de couverture par capture

- **#1, #5, #21** : la barre supérieure (nom, niveau, VIP, avatar, pièces,
  glands, boutons `+`), le badge GOALS et les 5 actions latérales sont dessinés
  par `ui_reborn::draw_hud` ; les **pastilles de collecte** (`MainCollectButton*`)
  ne sont pas dessinées. Le tiroir de filtre (#3) n'existe pas.
- **#4, #23** : le bouton `Skip` reste masqué tant que `SKIP_PRICE` vaut `None`
  (C1 PC-08, voir `ui_quests.rs`).
- **#8** : `ui_shop::draw_currency` ne distingue que pièce et gland ; le prix en
  **cœur** de l'onglet Friends n'est pas rendu.
- **#10, #11** : « Families Completed » affiche `-` (table des familles
  complétées non décodée, voir `ui_nursery.rs`).
- **#17** : `scene_ui::draw_page` dessine une page texte simple ; le gabarit
  violet/or de la capture relève de C6 (en attente).
- **#20, #25** : décor et libellé de chargement dessinés ; bandeau de tip et
  barre de progression non implémentés (à confirmer).
- **#27** : le bouton « Play » reste inactif et le coût affiche `?` tant que le
  coût d'entrée n'est pas décodé (`ui_minigames.rs`).

## 2. Écrans hors des 28 captures (non couverts / à confirmer)

| Écran | Capture | Module Reborn | Statut | Point à confirmer |
|---|---|---|---|---|
| Menu pause / options / langue / aide | aucune | `scene_ui::draw_page (Panel::Options\|Help\|Guide)` | à confirmer | aucune capture ; page texte simple, C5 en attente ; géométrie et états de R14 à confirmer |
| Succès | aucune | `main::draw_achievements_panel (Panel::Achievements, K)` | à confirmer | écran hors captures ; contenu et mise en page non observables |
| Déblocages | aucune | `main::draw_unlocks_panel (Panel::Unlocks, L)` | à confirmer | écran hors captures ; contenu non observable |
| Statut du village | aucune | `scene_ui::draw_page (Panel::Status, B)` | à confirmer | aucune capture ; page texte simple, C7 en attente |
| Événements calendaires / bonus quotidien | aucune | `scene_ui::draw_page (Panel::Events, E)` | à confirmer | aucune capture ; contenu et champs numériques à confirmer (C6) |
| Nom du village | aucune | `aucun` | non couvert | aucune capture, aucun module (C7) |
| Carte / social complet (liste d'amis) | aucune (proche de #28) | `aucun (C12 en attente)` | non couvert | aucune capture de l'écran complet ; carte du monde non implémentée (#28) |
| Tutoriel de première partie | aucune | `aucun (C15 en cours, ui_tutorial.rs)` | non couvert | aucune capture ; module réservé à C15, hors périmètre R20 |
| Détail d'objet boutique / confirmation d'achat | aucune | `ui_shop::draw_shop (shop_detail, shop_confirm)` | à confirmer | géométrie de R14 (décision de design), non observable sur les captures #6–#9 |
| Résultat de mini-jeu / pause en partie | aucune | `ui_minigames::draw_result`, `ui_minigames::draw_pause` | à confirmer | aucune capture ; gabarit R14 (modale centrée), à confirmer |
| États survol / appui / focus clavier / transitions | aucune (images fixes) | `ui_reborn::ButtonState`, `ui_reborn::focus` | à confirmer | non observables sur les 28 PNG ; règles R14 §0 à confirmer |

## 3. Légende des statuts

| Statut | Sens |
|---|---|
| `couvert` | écran dessiné par un module Reborn, éléments clés de la capture présents |
| `partiel` | écran présent mais un élément, une monnaie, un compteur ou un bouton manque (précisé dans la note) |
| `non couvert` | aucun module Reborn ne dessine cet écran (tâche dédiée en attente : C5, C6, C7, C12, C15) |
| `à confirmer` | non visible sur les captures (états interactifs, écrans absents) ou décision de design de R14 non validée |

## 4. Checklist de contrôle pour C17 (refonte visuelle)

Pour chaque famille d'écran : éléments clés à vérifier, états, captures de
référence et écart de départ constaté le 27 décembre 2026.

| Écran / famille | Captures de référence | Éléments clés à vérifier | États / variantes | Statut de départ | Point à confirmer |
|---|---|---|---|---|---|
| HUD village | #1, #5, #21 | barre supérieure (nom, niveau, VIP, avatar, pièces, glands, `+`), boutons GOALS (badge) et STUFF, 5 actions latérales, zoom ± et plein écran, pied XP | neige (#1, #5) et jungle (#21) ; survol des actions (tooltip) | partiel | pastilles de collecte absentes ; badge GOALS |
| Tiroir latéral | #3 | panneau vertical gauche : 5 icônes de filtre (bâtiment, gland, pomme, plante, mammouth) + GOALS | ouvert / fermé | non couvert | mécanisme d'ouverture et filtres à spécifier |
| Popups de contexte | #2, #26 | carte bleu clair ancrée au bâtiment, pointe, titre, bouton vert principal, 2 boutons orange (Move, Put Away), X rouge | bâtiment (#2) et jeu (#26) | non couvert | aucune clé `MessageContextButton*` utilisée par le code |
| Boutique STUFF | #6, #7, #8, #9 | panneau orange, onglets verticaux, onglet actif orange + badge, compteur `X/Y Unlocked`, 2 fiches/page, prix vert, pastille « i », X rouge | New, Decorations, Friends (cœur), Animals (gland/pièce) ; grille 3×2 | couvert (#6, #7, #9) / partiel (#8) | prix en cœur (#8), chevron de défilement des onglets |
| Inventaire / Collections | #15, #16 | onglets blancs INVENTORY/COLLECTIONS, panneau orange, grille (4 colonnes + 5ᵉ coupée), quantités `xN`, bouton « Place », coche verte, barre « Reward », X rouge | onglet actif/inactif, carte terminée, carrousel | couvert | inventaire vide, détail de collection (à confirmer) |
| Nurserie | #10, #11, #12, #13 | panneau bleu, en-tête bleu moyen, 3 nids (largeur ~20 %), cadenas, badges violets, compte à rebours, pied « Families Completed/Available », X rouge | nid vide, verrouillé, œuf en incubation, bébé prêt | couvert (#12, #13) / partiel (#10, #11) | compteur « Families Completed » à `-` |
| Quêtes et dialogues | #4, #22, #23, #24 | panneau bleu (#4) ou vert citron (#22/#23), personnage en débord, ligne d'objectif `N / M — consigne`, boutons Go There!/Skip, modale de confirmation 2 boutons, X rouge | étape 1, étape 2, confirmation | couvert (#22, #24) / partiel (#4, #23) | bouton Skip masqué (prix non décodé) |
| Mini-jeux | #27, #14 | menu bleu clair (2 vignettes de règles, carte aperçu, boutons orange/green, pastilles pied, X rouge) ; en jeu : 3 œufs + barre de progression | menu, en cours, pause, résultat | partiel (#27) / non couvert (#14) | coût d'entrée non décodé (bouton Play inactif) ; résultat/pause à confirmer |
| VIP | #17 | cadre orange/doré, médaillon VIP, bandeau doré « Platinum Benefits », liste d'avantages, bouton `+`, X rouge | niveau courant (Platinum) | partiel | gabarit violet/or (C6) |
| Boutique IAP | #18, #19 | onglet « Costs real money », solde en haut à droite, grille 3×2, boutons verts « FREE », personnage en débord, X rouge | pièces (#18), glands (#19) | non couvert | écran IAP (C6) |
| Chargement | #20, #25 | illustration de fond, bandeau de tip coloré, barre de progression | jungle (#20), glace (#25) | partiel | bandeau de tip et barre de progression à créer |
| Carte du monde | #28 | océan, îles, étiquettes villages nommées, HUD simplifié (cœur, maison, sac), boutons bas, flèches | village courant, visitables | non couvert | écran de carte (C12) |

### Contrôles transverses C17

- [ ] Aucun texte codé en dur : libellés issus des clés `.LANG` / tables
  locales (familles listées dans la matrice).
- [ ] Palette et z-order conformes à `ui-reborn-ecrans.md` §0 (aucun panneau
  opaque sur la carte, X rouge au-dessus des panneaux).
- [ ] Positions en pourcentage transposables entre 1168×730 (capture) et
  938×522 (canvas client) sans chevauchement.
- [ ] États survol / appui / focus clavier définis (§0 R14) et vérifiés au
  clavier et à la souris.
- [ ] Captures avant/après hors dépôt en **1280×720** et **938×522** pour
  chaque écran modifié.
- [ ] Tests Rust ciblés verts et `git status` propre (aucune capture ni asset).

## 5. Checklist pour V13 (validation de l'UI Reborn)

Preuves locales attendues, **hors dépôt**, dans `~/iav-validation/ui-reborn/` :
une capture **1280×720** et une capture **938×522** par écran, nommées
`<écran>-1280x720.png` et `<écran>-938x522.png` (aucune dans Git). Lancer le
client avec un profil isolé (`./dev run` ou `REBORN_SAVE` dédié), jamais le
profil réel.

| Preuve attendue (2 résolutions) | Capture(s) de référence | Ce qu'il faut comparer |
|---|---|---|
| `hud-village-*.png` | #1, #5, #21 | barre supérieure, GOALS/STUFF, actions latérales, badge, biomes neige et jungle |
| `tiroir-*.png` | #3 | 5 icônes de filtre + GOALS |
| `popup-contexte-*.png` | #2, #26 | ancrage, titre, bouton vert, 2 boutons orange, X |
| `boutique-*.png` (4 onglets) | #6–#9 | onglets, compteur `X/Y Unlocked`, fiches, prix (pièce/gland/cœur), X |
| `inventaire-*.png`, `collections-*.png` | #15, #16 | onglets, grille, quantités, « Place », coche verte, barre Reward |
| `nurserie-*.png` (4 états) | #10–#13 | nids, cadenas/badges, compte à rebours, pied Completed/Available |
| `quetes-*.png`, `dialogue-*.png`, `confirmation-*.png` | #4, #22, #23, #24 | panneaux, objectif, Go There!/Skip, boutons de confirmation |
| `mini-jeu-menu-*.png`, `mini-jeu-partie-*.png` | #27, #14 | règles, aperçu, boutons, pastilles, barre de progression |
| `vip-*.png`, `iap-*.png` | #17, #18, #19 | médaillon/bandeau doré ; onglet « Costs real money », grille 3×2, boutons FREE |
| `chargement-*.png` | #20, #25 | décor, bandeau de tip, barre de progression |
| `carte-*.png` | #28 | océan, étiquettes villages, HUD simplifié, boutons bas |
| `pause-*.png`, `statut-*.png`, `succes-*.png` | aucune | cohérence avec R14 §0/§6, aucun libellé brut ni marqueur `[n]` |

Contrôles V13 associés :

- [ ] Les 28 captures originales restent intactes : `python3
  tools/ui_capture_matrix.py --strict` sort en code 0.
- [ ] Chaque preuve est comparée à la capture de référence listée ci-dessus
  (éléments présents/absents, lisibilité, chevauchements, libellés bruts,
  marqueurs `[...]`, focus, molette, confirmation d'achat).
- [ ] Les raccourcis de `docs/joueur.md` sont vérifiés sans régression
  (`P`, `G`, `N`, `O`, `K`, `L`, `M`, `Échap`, flèches, `Entrée`).
- [ ] La sauvegarde `iav_save.bin` reste compatible (hors périmètre R20).
- [ ] Aucune capture ni sauvegarde versionnée (`tools/infra/guard.py`).

## 6. Limites et points à confirmer

- **Une seule résolution de référence** (1168 × 730) et un seul jeu de
  captures : les états survol/appui/focus, les transitions et les sons ne
  sont pas observables sur image fixe (confiance faible, R14 §0).
- **Couverture évaluée le 27 décembre 2026** avant intégration de C17 et C15 ;
  C5 (pause/options), C6 (VIP/IAP), C7 (statut/social) et C12 (carte) sont
  encore bloquées : les statuts `partiel` et `non couvert` correspondants
  devront être réactualisés après leur intégration.
- **Écrans sans capture** : options, succès, déblocages, statut du village,
  événements, nom du village, social complet, tutoriel, détail/confirmation
  d'achat boutique, résultat/pause de mini-jeu ; leur contrôle se limite à la
  cohérence avec R14 et sont marqués `à confirmer`.
- **Raccourcis** : seuls ceux documentés dans `docs/joueur.md` figurent dans
  la matrice ; les raccourcis des écrans non encore livrés (carte, pause) ne
  sont pas inventés et restent `—`.
- **Familles `.LANG`** : listées d'après le catalogue
  `tools/ui_reborn_labels.py` (R13/R18) ; leur présence effective dans les
  blobs du cache local est vérifiée par cet outil, pas ici.
- **Aucun élément inventé** : chaque ligne provient de
  `inventaire-captures.md` (R12), `ui-reborn-ecrans.md` (R14) et de la lecture
  du code `crates/reborn-app/src/*.rs` ; un module absent est noté
  `non couvert` ou `à confirmer`.
