# SRC05 — Couverture des panneaux et variantes

Enquête et recette, base `eef9dadb6af65e957d2b1f542e014eee8331f4d7`, branche
`agent/ui-src05`, worktree
`/home/yatomi/code/perso/ice-age-village-reborn-agents/ui-src05` (28 décembre
2026).

**Périmètre** — lecture seule de `crates/reborn-app/src/main.rs`,
`crates/reborn-app/src/ui_reborn.rs`, `crates/reborn-app/src/scene_ui.rs`.
Lecture complémentaire (sans écriture) de `ui_menu.rs`, `ui_shop.rs`,
`ui_online_store.rs` et `reborn-render::scenes` pour vérifier les appelants
cités. Aucun code Rust, manifeste, CI, board, `PROGRESS.md`, fiche existante
ni `research/**` modifié. Aucune session Ghidra, aucune capture, aucune
comparaison d'image.

Livrable : cette note + quatre fiches filles sous
`docs/progress/tasks/ui/suites/` (trous de couverture §11).

---

## 1. Décisions et méthode

- **D1 — Responsable unique.** Le responsable d'une variante est le titulaire
  de la fiche dans la [table des C34–C80](tasks/ui/README.md) pour un
  identifiant `P`, ou la [fiche active](board.md) du domaine pour un écran
  sans numéro. Les deux tables sont disjointes : un `P` n'a qu'un titulaire.
- **D2 — Fenêtre sans identifiant.** État de navigation du client qui ne
  correspond à aucun `P` de la carte 64 (succès, déblocages, statut, options,
  lecture, journal de quêtes, mini-jeux, tutoriel, modales, bandeaux).
- **D3 — Écran externe.** Page web ou service hors application : callbacks
  « pages web » de `P=12` (fiches 4, 6, 11, 12, 13), pages de lecture locales
  (`ui_menu::Page`), boutique en ligne `P=29`, IAP `P=90`, SNS `P=45`,
  cloud `P=59…64`, carte du monde `P=44/57`.
- **D4 — Popup.** Couche modale au-dessus d'un panneau : file de complétion
  (`Window::Popup`), dialogue de quête (`Window::Quest`), confirmation
  d'achat/vente, bandeau `notice`, popups OK `P=40/49/79`, popups génériques
  `P=41/44/58`.
- **D5 — État indisponible.** Donnée absente, cache incomplet, service hors
  ligne, cible sans écran, entrée verrouillée ou transition verrouillée.
- **D6 — Une source absente laisse le point ouvert.** Aucun jugement visuel
  n'est tiré d'une capture ; un écart n'est affirmé que lu dans le code client
  ou dans une note décodée.
- **D7 — Route déclarée ≠ route atteignable.** Une entrée de `scene_ui::layout`
  ou de `ui_reborn::Window` n'est comptée comme atteignable que si un appelant
  de production la construit et si la garde d'entrée la laisse passer.

Comptage de couverture `P` (union C34–C80, [README](tasks/ui/README.md)) :
**116 identifiants `0…115`, 116 titulaires, 0 doublon, 0 identifiant
orphelin.** Aucun `P` n'est sans responsable ; les trous constatés portent
tous sur des **variantes sans numéro** (D2–D5), pas sur la numérotation.

---

## 2. Fichiers lus

| Chemin | Usage |
|---|---|
| `AGENTS.md`, `crates/reborn-app/AGENTS.md` | règles, périmètre, tests |
| `docs/developpement.md`, `docs/orchestration.md` | point d'entrée, remise |
| `docs/progress/board.md`, `docs/progress/tasks/ui/COORDINATION.md` | file active, réservations |
| `docs/progress/tasks/ui/README.md` | table `P` → responsable (C34–C80) |
| `docs/progress/tasks/ui/suites/{C72-01…06,C74-01,IC1-cablage-client}.md` | fiches filles existantes |
| `docs/progress/tasks/ui-{ext01…ext12}.md` | périmètres des fiches actives « Autres écrans » |
| `research/75-audit-dossiers-ui.md`, `research/64-ui-panneaux.md`, `research/65-ui-socle.md`, `research/66-panneau-ui.md`, `research/74-p30-preparation.md` | sources `P`, socle, `P=12`, `P=30` |
| `crates/reborn-app/src/main.rs` (7536 l.) | `Panel`, `toggle_panel`/`close_panel`, `menu_action`, `Reading`, `layers`, boucle de jeu, dessin, tests |
| `crates/reborn-app/src/scene_ui.rs` (1749 l.) | `HUD_ACTIONS`, `SHORTCUTS`, `layout`, `Panel::screen`, `Controls`, `draw_page`, `Selection`, `Rows` |
| `crates/reborn-app/src/ui_reborn.rs` (1800 l.) | `Window`, `Detail`, `Back`, `PointerEvent`, `Navigation`, `ScreenMap`, kit |
| `crates/reborn-app/src/ui_menu.rs`, `ui_shop.rs`, `ui_online_store.rs` | lecture seule des appelants cités (`MenuOutcome`, `Page`, `unavailable_label`, `MODULE` P=29) |
| `crates/reborn-render/src/scenes/catalog.rs` | `enum Screen` (15 variantes dont `Screen::ALL`) |

Aucun fichier d'asset, de cache, de sauvegarde, de `.LANG` ni de capture n'a
été ouvert ni recopié.

---

## 3. Commandes réellement lancées

| Commande | Résultat |
|---|---|
| `git status --short` / `git status -sb` | branche `## agent/ui-src05`, arbre propre avant remise |
| `git rev-parse HEAD` | `eef9dadb6af65e957d2b1f542e014eee8331f4d7` |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `test result: ok. 265 passed; 0 failed; 1 ignored` (binaire `reborn_app-5533da8266d1705d`, 0,01 s après compilation) |
| `grep` de contrôle (`Panel::`, `Page::`, `ui_menu::`, `controls.enable`, `notice`, `SHORTCUTS`, `HUD_ACTIONS`) | comptages et sites d'appel cités ci-dessous |

Aucun test n'a été ajouté ni modifié (périmètre lecture seule). Les
vérifications ci-dessus portent donc sur l'existant : elles confirment que le
périmètre lu compile et que la suite `reborn-app` reste verte, elles ne
prouvent aucun comportement des trous décrits.

---

## 4. Débouchés du HUD (`P=0`) : déclaré ↔ atteignable

Source des attentes : [64 §4](../../../research/64-ui-panneaux.md) et
[63](../../../research/63-hud-code.md). Sites client : `scene_ui.rs`
`HUD_ACTIONS` (l. 112–118), `village_controls` (l. 128–146),
`village_hit` (l. 148–186) ; `main.rs` boucle (l. 4174–4200, 4233–4278).

| Entrée `P=0` | Appelant décodé | `P` | Route client | Résultat mesuré | Confiance | Responsable |
|---|---|---|---|---|---|---|
| i=83 `Shop` | `4945ec` → `497640(ui,0x0d,0,1)` | 13 | `HUD_ACTIONS[0]` → `Screen::Shop` → `Panel::Shop` → `ui_shop::draw_shop` | atteint ; `toggle_panel` + `sfx_ui_open` ; deux entrées de plus (`coins_plus`, `acorns_plus`) visent aussi `Shop` (attribution par devise, note 65) | élevée (client), M (cible devise) | C40 / BOUT01 |
| i=85 `Collection` | `493fcc` → `4cc148` → `497640(ui,0x1e,0,1)` | 30 | `HUD_ACTIONS[2]` → `Panel::Collections` → `ui_shop::draw_collections` | atteint mais **objet différent** : galerie `21_012`, pas les 50 fiches `19_030` ; cue `Nursery` absent | élevée (fait), M (capture) | C43 / COL01 |
| i=87 `Breeding` | `4d0708` → `494228` → `497640(ui,0x13,0,1)` | 19 | `HUD_ACTIONS[1]` → `Panel::Nursery` → `ui_nursery::draw_nursery` | atteint ; mapping `P=19` non réconcilié avec `P=30` (note 74 §1.3) | élevée (route), M (contenu) | C46 / NUR01 |
| i=91 `Menu` | `49e3a4` → `497640(ui,0x0c,0,1)` | 12 | `HUD_ACTIONS[4]` → `Panel::Help` → `ui_menu::draw` | atteint ; `MenuState`, `input_ready`, `transition_locked` ; aucun `73f004` (pas de clip), fondu `Panel` | élevée | C39 / EXT02 |
| i=7 avatar | `4cc6d0` → `497640(ui,0x33,0,1)` | 51 | `village_controls` → `Screen::VillageStatus` → `Panel::Status` → `scene_ui::draw_page` + `name_input` (touche Entrée) | atteint ; l'édition du nom ne s'ouvre que par Entrée dans le panneau, pas depuis le HUD | élevée (client), M (cible) | C64 / EXT04 |
| i=99 `Social` | `493de0` (chemin non résolu, note 64 §4) | — | `HUD_ACTIONS[3]` → `Panel::Achievements` | client redirige vers Succès ; la cible sociale reste **inconnue**, aucune équivalence prouvée (note 75) | élevée (client), inconnue (cible) | SOC01 (dépend SRC08/SRC01) |
| fiche 52 `GOALS` | bascule `UI+a28` (M) | — | `hud_goals` → `HudState::toggle_goals` → bouton `Quests` | atteint ; ouvre `Panel::Quests` | moyenne | HUD08 / C38 |
| fiche 79 `STUFF` | bascule `UI+a27` (M) | — | `hud_tools` → `HudState::toggle_tools` → colonne `HUD_ACTIONS` | atteint ; tiroir fermé = colonne masquée et inerte (test `hud_actions_hidden_when_drawer_closed_and_priority_decoded`) | moyenne | HUD09 / C38 |
| fiche 67 `VIP` | non tracé en 64 | — | `Action::Open(Screen::Vip)` | atteint | moyenne | C38 / EXT08 |

---

## 5. Fenêtres et variantes sans identifiant `P` (D2)

Colonnes : entrée (route réelle) · appelant · fonction · origine de la donnée
· état attendu · résultat mesuré · confiance · responsable.

| # | Variante | Entrée | Appelant | Fonction | Origine donnée | État attendu | Résultat mesuré | Conf. | Responsable |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Chargement | démarrage, 0,9 s | `main.rs` l. 3619 | `scene_ui::intro(true)` + `skin.loading_background` | `.LANG` `MainMiscLoading`/`MainMiscTapToCont`/`MessageLoadingScreenHint1` | `P=1` (note 64), `MainMiscLoading` | écran + barre de progression locale (`title_clock / 0.9`) ; bascule automatique à 0,9 s ou sur Entrée/clic ; un seul hint `Hint1` | élevée | EXT01 / C56 |
| 2 | Titre | après chargement | `main.rs` l. 3697–3712 | `scene_ui::intro(false)` + `skin.title` | `.LANG` `MainContinue`, `SNS_Game_Title` | titre/menu, `P=12`/`0x0c` (M, note 65) | atteint ; `sfx_ui_confirm`, `transition_screen(0x0c)`, journal `MAIN_MENU_PANELS` | élevée (client), M (cible) | EXT01 / C56 |
| 3 | Journal de quêtes (GOALS) | touche `G`, bouton `Quests` du tiroir | `scene_ui::SHORTCUTS` (l. 521) | `ui_quests::draw_goals` | `21_004` + sauvegardes quêtes | aucun `P` (note 65) | atteint ; navigation ↑↓ + Entrée + molette via `quest_sel` | élevée | C53 / QST02 |
| 4 | Dialogue de quête | Entrée dans GOALS | `quest_panel_action` → `apply_quest_flow_input` | `ui_quests::draw_flow` | `IceAgeQuestStatuses`, `Window::Quest` | `P=24` (dialogue) / `P=9` (récompense) | atteint ; Entrée/Espace valide, Échap ferme ; priorité modale au-dessus du panneau | élevée | C54 / QST04-06 |
| 5 | Fiche de détail boutique (`Detail::Sheet`) | touche `I`, `Selection::Info` | `main.rs` l. 4358–4364 | `ui_shop::draw_shop(shop_detail)` | `21_002`/`21_001` | fenêtre de détail | atteint ; Échap ferme le détail avant le panneau (`nav.back` → `Back::Detail`) | élevée | BOUT06 / C40 |
| 6 | Confirmation d'achat (`Detail::Confirm`) | Entrée, `Selection::Buy` | `confirm_shop_purchase` | `ui_shop::draw_shop(confirm)` | devis `Simulation::quote` | `P=43`/`112` | atteint ; ±`PurchaseState`, refus sans débit, écriture refusée = aucun débit (tests `write_failure…`, `shop_purchase_requires_a_distinct_confirmation`) | élevée | C41 / BOUT07 |
| 7 | Fiche nurserie (`nursery_detail`) | clic carte, `Selection::NurseryDetail` | `ui_nursery::draw_detail` | `21_001` + `IceAgeBreeding` | aucun `P` propre | atteint ; Échap referme la fiche avant le panneau | élevée | C46 / NUR03 |
| 8 | Onglets inventaire/collections | `Tab`, `Selection::{InventoryTab,CollectionsTab}` | `CollectionsState::toggle_tab` | `ui_shop::draw_collections` | `21_012`/`21_001`/`IceAgeCollections` | `P=21`/`P=30`/`P=13` (alias non tranchés) | atteint ; sélections conservées, `clamp_collections` avant tirage | élevée | C42/INV01 + C43/COL01 |
| 9 | Succès | touche `K`, HUD `Social` | `ui_achievements::draw_achievements_page` | `21_005`/`IceAgeNewAchievements` | aucun `P` | atteint ; `Tab` filtre, ↑↓/molette défilent ; **aucune ligne cliquable** (`hits` non alimenté) | élevée | EXT05 / C45 |
| 10 | Déblocages | touche `L`, bouton du panneau statut | `ui_unlocks::draw_unlocks_page` | `21_011`/`21_018` | aucun `P` | atteint ; même limite : pas de ligne cliquable | élevée | EXT07 / C45 |
| 11 | Statut du village | HUD avatar, touche `B` | `scene_ui::draw_page(Panel::Status)` | `Game` (niveau, XP, pièces, glands, objets) | aucun `P` (nom = `P=51`) | atteint ; **libellés en dur** « Niveau / Pièces / Glands / Objets / Succès » (scene_ui l. 631–640) | élevée | EXT04 / C64 |
| 12 | Édition du nom | Entrée dans statut | `name_input` (`identity::Editor`) | `profile.name` | `P=51` | atteint ; Entrée soumet, refus = bandeau `unavailable_label` localisé (aucun écrivain de nom identifié) | élevée | C64 / EXT04 |
| 13 | VIP | touche `V`, lien depuis Événements | `ui_vip::draw` | `21_022`–`21_025` | `P=103` | atteint ; fiche de pack IAP = sous-niveau | élevée | EXT08 / C62 |
| 14 | Événements | touche `E`, lien depuis VIP | `ui_vip::draw(Panel::Events)` | `21_014`/`21_016`/`21_017` | aucun `P` (`P=22` voisin) | atteint via `ui_vip` ; le corps homonyme de `scene_ui::draw_page` (l. 644) n'est jamais atteint | élevée | EXT09 / C61 |
| 15 | Lecture (Guide/Crédits/Contact/Policy) | fiche 4 de `P=12`, fiches 3/10/11 | `Reading::draw` | `21_021`, `21_027`, `.LANG` | `P=91`/`25`/`26`/`34`/`108` | hébergé dans `Panel::Guide` ; flèches = pages, Entrée = crédits puis confirmation de lien | élevée | C58 / EXT02 |
| 16 | Options | fiche 2 de `P=12`, touche `F7` | `scene_ui::draw_page(Panel::Options)` | `Preferences`, `menu.audio`, `menu.language` | `P=27`/`46` | atteint ; commandes `−/Son/+/Langue`, `controls.enable(id, audio.is_some())` les désactive sans audio | élevée | EXT03 / C57 |
| 17 | Mini-jeux (`Window::Arcade`) | touche `M` (village), lien « Mini-jeux » du Help générique (inatteignable, §12) | `arcade_open` → `ui_minigames` | `21_018` | `P=48`/`88`/`52`/`68`/`69`/`89` | atteint par `M` seulement ; partie payante désactivée (PC-20) | élevée | EXT11 / C70-C71 |
| 18 | Popup de complétion | file `completion` | `ui_completion::draw_completion` | `21_005`, `21_012` | `P=23`/`37`/`70` | atteint ; Entrée/Espace/clic valident, `T` partage, Échap retire ; priorité `Window::Popup` | élevée | C44 / QST06 |
| 19 | Tutoriel | état `tutorial` actif | `tutorial.draw` | `.LANG` `TutorialsTutorial*` | aucun `P` | atteint ; `locked` dès que le tutoriel est actif (§7) | élevée | C55 / QST07 |
| 20 | Fiche d'entité, bulles de collecte | clic village / clic bulle | `scene_ui::world::draw_card`, `draw_bubbles`, `BubbleInput` | `21_001` + `Game.objects` | `P=6`/`7`/`85`/`86` | atteint ; appui-relâchement capturé, geste annulé si la caméra bouge (tests `world::cases`) | élevée | VIL09 / C48-C50 |
| 21 | Bandeau `notice` | actions refusées (pose, quête verrouillée, nurserie, nom) | `main.rs` l. 5939–5952 | chaînes locales **et** littéraux en dur | aucun `P` | pas de propriétaire | texte `Placement impossible` en dur (l. 1933) ; premier tri des raisons : voir §11 fiche SRC05-03 | élevée | **trou** → SRC05-03 |
| 22 | Flash de sauvegarde | écriture de sauvegarde | `main.rs` l. 5953–5962 | littéraux `Sauvegarde OK` / `Echec sauvegarde` | aucun `P` | pas de propriétaire | textes français en dur, hors `.LANG` | élevée | **trou** → SRC05-03 |
| 23 | Reprise sans textures | cache sans aucun atlas | `main.rs` l. 3006–3030 | `draw_text(format!("no textures found in {}"))`, `Entree ou clic ici pour reessayer` | aucun `P` | état d'erreur actionnable, localisé | boucle `Escape`/`Entrée`/clic ; textes en dur, hors `.LANG`, hors périmètre d'écriture d'EXT01 (`scene_ui.rs`) | élevée | **trou** → SRC05-02 |

---

## 6. Écrans externes (D3)

| # | Variante | Entrée | Appelant | Fonction | Origine donnée | État attendu | Résultat mesuré | Conf. | Responsable |
|---|---|---|---|---|---|---|---|---|---|
| E1 | `P=12` fiche 4 (`MainHelp`) : pages web `customer_care_*`/`_reset_currencies` | clic fiche 4 | `menu_action` → `MenuOutcome::OpenSubpage(Panel::Guide)` | `ui_menu::outcome` | `.LANG`/cache guide | page web externe ; échec réseau → `sfx_ui_denied` | client remplace par la lecture locale (Guide) ; `sfx_ui_select` (son d'origine du clic), pas `denied` | élevée (client), moyenne (cible) | C58 / EXT02 |
| E2 | `P=12` fiche 6 (suppression de compte) | clic fiche 6 | `MenuOutcome::Unavailable(AccountDeletion)` | `ui_menu::activate` | URL avec `fed_id`/`gdid` (note 66 §8) | page web ; `sfx_ui_denied` hors réseau | aucun écran, aucun bandeau : seul un `event!` de journal + `sfx_ui_denied` | élevée | **trou** → SRC05-01 |
| E3 | `P=12` fiche 11 (confidentialité) | clic fiche 11 | `menu_action` → `Page::Policy` | `Page::content` → `.LANG` `Android_IAPL_GameloftPolicy_Pub` | clé `.LANG` | page « privacy » web | ouvre `Panel::Guide` avec le texte local si la clé existe ; sinon `reading.open` rend `false` et **rien ne se produit** (ni son, ni journal) | élevée | **trou** → SRC05-01 |
| E4 | `P=12` fiches 12/13 (conditions, cookies) | clic fiches 12/13 | `MenuOutcome::Unavailable(Terms|Cookies)` | `ui_menu::activate` | pages web `terms`/`cookies` | page web ; `denied` hors réseau | aucun écran : `event!` + `sfx_ui_denied` | élevée | **trou** → SRC05-01 |
| E5 | `P=12` fiche 5 (Didomi) et fiche 7 (`DLC`) | clic fiches 5/7 | `MenuOutcome::Unavailable(Consent|Dlc)` | `ui_menu::activate` | `P=41` (note 66 §8) | `P=41` (popup générique) | visibilité pilotée par `MenuState::{consent_visible,dlc_visible}` (défaut faux) → fiches masquées ; si visibles, journal seul | moyenne | C60 (P=41) / EXT12 |
| E6 | `P=12` fiche 10 (crédits) | clic fiche 10 | `menu_action` → `Page::Credits` | `Page::content` → `21_021.bin` | table cache | `P=34` (`MainCredits` + version) | atteint si la table existe ; sinon échec silencieux (même chemin que E3) | élevée | C58 / EXT02 |
| E7 | `P=12` fiche 3 (support) | clic fiche 3 | `menu_action` → `Page::Contact` | `Page::content` → `21_027.bin` | table cache | `P=25`/`108` | atteint si table ; flèches ←/→ alternent `Contact`/`ContactAlternate` | élevée | C58 / EXT02 |
| E8 | Confirmation de lien externe | Entrée dans `Policy`/`Contact` | `Reading::draw` → `reader.request_link(available)` | `.LANG` `MessageCoppa_Confirm` | `.LANG` | dialogue de confirmation avant sortie | aucun navigateur : bandeau local 2,5 s, aucun envoi | élevée | C58 / EXT12 |
| E9 | Boutique en ligne `P=29` | déclarée par `C72-02` | `mod ui_online_store;` (main.rs l. 33) | module autonome 17 tests | catalogue injecté | ouvert par boutons 18/22 de `P=30` | **aucun appelant de production** : module déclaré et testé, jamais instancié | élevée | C72-02 / EXT10 |
| E10 | `P=45` SNS, `P=18` communauté, `P=59…64` cloud | aucune route client | — | absent de `Panel` et de `HUD_ACTIONS` | — | écrans externes | **absents** du client ; `Social` redirige vers Succès (§4) | élevée (absence) | C66, C65, C67 |
| E11 | `P=90` IAP | onglet IAP de `ui_vip` | `ui_vip::draw` | `21_022`+ `.LANG` `MessageIAP_*` | `P=90` | catalogue d'offres, paiement simulé | atteint ; aucun paiement réel (tests `offline_catalog`, `iap_pack_labels…`) | élevée | C63 / EXT10 |

---

## 7. Popups (D4)

| # | Variante | Entrée | Appelant | Fonction | Origine donnée | État attendu | Résultat mesuré | Conf. | Responsable |
|---|---|---|---|---|---|---|---|---|---|
| P1 | Complétion collection/succès | événement cœur | `completion.notify` → `Window::Popup` | `ui_completion::draw_completion` | `21_005`/`21_012` | `P=23`/`37`/`70` | atteint ; deux items = deux fenêtres ; `acknowledge`/`back`/`share_target` ; aucun rejeu au chargement | élevée | C44 |
| P2 | Quête terminée | `quest_completed_queue` | `QuestFlow::Complete` | `ui_quests::draw_flow` | `IceAgeQuestStatuses` | `P=24`/`9` | atteint ; déclenché par `sfx_character_popup`+`sfx_ui_quest_complete` | élevée | C54 |
| P3 | Confirmation d'achat | `Selection::Buy`/Entrée | `shop_confirm` | `ui_shop::draw_shop` | devis | `P=43`/`112` | atteint (voir §5 #6) | élevée | C41 |
| P4 | Confirmation vente/rangement | `Selection` boutique/inventaire | `ui_shop` | `P=33` | tables | atteint ; libellé `MessageSell` sinon `unavailable_label` | élevée | C42 |
| P5 | Popups OK `P=40`/`49`/`79` | aucune route client | — | `scene_ui::layout` n'en porte aucun | — | `MainOKLabel`/`MainYes`/`MainNo` | **absents** ; les bandeaux `notice` jouent ce rôle | élevée (absence) | C59 |
| P6 | Popups génériques `P=41`/`44`/`58` | fiches 5/7 de `P=12` seulement | `ui_menu::activate` | — | tables `1659cb0`/`165a2f4`/`16598fc` | 3 tables multi-variantes | **absents** ; `P=44`/`58` (réseau, cloud, mini-jeux) ne sont atteints par aucune route | élevée (absence) | C60 |
| P7 | Bandeau `notice` | voir §5 #21 | `main.rs` l. 5939 | littéraux + `.LANG` | — | pas de propriétaire | voir fiche SRC05-03 | élevée | **trou** |
| P8 | Bandeau de sauvegarde | voir §5 #22 | `main.rs` l. 5953 | littéraux | — | pas de propriétaire | voir fiche SRC05-03 | élevée | **trou** |
| P9 | Bannière de niveau | `last_level < cur_level` | `level_up_events`/`level_up_message` | `21_022`+`ProgressionTables` | `P=11` (C72-01) | bannière + son `sfx_ui_level_up` | atteint ; repli `NIVEAU {n} !` et `+X pieces (VIP …)` en dur (l. 2436) ; panneau `P=11` (`ui_levelup`) jamais instancié | élevée | EXT06 / C72-01 |
| P10 | Alertes glands `P=112` | aucune route | — | — | — | `MainAlerts_Acorn_Confirmation` | **absent** ; `acorns_plus` ouvre la boutique (M) | moyenne | C41 |

---

## 8. États indisponibles (D5)

| # | Variante | Entrée | Appelant | Fonction | Origine donnée | État attendu | Résultat mesuré | Conf. | Responsable |
|---|---|---|---|---|---|---|---|---|---|
| I1 | Transition verrouillée | ouverture/fermeture de panneau | `ui_menu::transition_locked` / `input_ready` | `Fade` | durée `Transition::PANEL` | aucune activation pendant le fondu | `locked` bloque `controls.read`, `pressed` et `Rows::new` ; `hits.clicked` refuse hors `alpha == 1.0` | élevée | C39 / GEO07 |
| I2 | Cible de menu sans écran | fiches 3/5/6/7/10/11/12/13 | `ui_menu::outcome` → `Unavailable` | `ui_menu::activate` | — | action de sortie ou message | journal + son ; **aucun bandeau ni issue visible** pour 6/12/13 | élevée | **trou** → SRC05-01 |
| I3 | Contenu de lecture absent | table `21_021`/`21_027` ou clé `.LANG` manquante | `Reading::open` → `false` | `menu_action` l. 1736 | cache | page ou message d'indisponibilité | **retour silencieux** : ni panneau, ni son, ni journal | élevée | **trou** → SRC05-01 |
| I4 | Audio indisponible | `audio.is_none()` | `controls.enable(id, false)` (l. 6152) | `Scene::enable_command` | device audio | commandes désactivées | grisées (`GRAY`), non activables ; état Options affiche `MainOffLabel` | élevée | EXT03 |
| I5 | Article verrouillé / hors budget | `shop_unlock_refusal`, `item_cost` | `controls.enable("confirm", …)` l. 6159 | `ui_shop` | `21_011`/`21_018`, `Simulation::balance` | raison localisée, bouton inactif | `unavailable_label` = `MessageItemIsLocked` → `MarketItemSoldOut` → `?` ; refus sans débit | élevée | C40 / BOUT07 & EXT12 |
| I6 | Liste vide | catégorie sans article, inventaire vide, collections vides | `ui_shop::empty_list_label` | `ui_shop` | cache | libellé localisé | `MessageCollectionItemLocked` → `?` | élevée | BOUT03 / INV01 |
| I7 | Tables de jeu absentes | cache sans `21_012`/`21_005` | `CollectionLog::from_table`/`from_plaintext` | `main.rs` l. 2876–2908 | cache | écran vide ou message | `defs` vide → panneaux vides ; pas de message dédié (relevé note 74 §5.2 B10) | élevée (client), inconnue (cible) | EXT12 / COL01 |
| I8 | Familles indisponibles (nurserie) | nid libre | `nursery_activate` | `ui_nursery` | aucune table de familles | notice `MessageBreedingMenu_NoFamilies` | notice + `sfx_ui_denied` ; compteur `Info1` = `-` | élevée | NUR05 / C46 |
| I9 | Avantages VIP absents | liste vide | `scene_ui::draw_page` (corps mort) / `ui_vip` | `ProgressionTables::benefits` | `21_022` | ligne d'indisponibilité | `ui_vip` : test `benefits_are_localized…` ; le repli « Avantages indisponibles » de `draw_page` n'est jamais atteint | moyenne | EXT08 |
| I10 | Clé de traduction absente | toute clé | `ui_reborn::localized` | `.LANG` | `MessageQuestionMark` | libellé générique | `?` + `event!` ; test `missing_loc_key_uses_generic_localized_label` | élevée | ART07 / ART08 |
| I11 | Glyphe absent | texte rendu | `ui_reborn::replace_missing_glyphs` | police bitmap | `.LANG` | glyphe de repli | repli par clé existante, jamais de chaîne en dur | élevée | ART08 |
| I12 | Hors ligne | aucune requête réseau dans le client | `Reading::request_link` | — | — | bandeau + action de sortie | aucune sortie réseau ; seul le bandeau `MessageCoppa_Confirm` | élevée | EXT12 / C58 |
| I13 | Aucune texture | cache sans atlas | boucle `main.rs` l. 3006–3030 | `load_atlases` vide | disque | écran d'erreur localisé, sortie ou reprise | textes en dur ; `Escape` quitte, `Entrée`/clic réessaie | élevée | **trou** → SRC05-02 |
| I14 | Serveur absent (POPUP réseau) | `P=29`, `P=44`, `P=58` | — | — | — | popup `MainNoInternetConnection` | aucune route, aucun réseau dans le client | élevée (absence) | C72-02 / EXT12 |

---

## 9. Routes déclarées mais non atteignables

Constat mesuré par lecture de `scene_ui.rs` (aucun test ne le couvre) :

| Élément déclaré | Site | Raison mesurée | Impact | Responsable |
|---|---|---|---|---|
| `scene_ui::layout(Screen::Help)` (grille de liens Boutique/Quêtes/… et liens Aide/Options) | `scene_ui.rs` l. 273–291 | `Panel::Help` est dessiné par `ui_menu::draw` et `Controls::read` retourne `None` pour `Screen::Help` (l. 397) | la grille et ses 12 raccourcis ne sont jamais affichés ni cliquables | C39 / EXT02 |
| `scene_ui::layout(Screen::MiniGames)` | l. 246 | l'arcade dessine ses propres boutons ; seule `Action::Back` y figure | le lien « Mini-jeux » du Help générique est inatteignable, l'arcade n'est ouverte que par `M` | EXT11 / HUD09 |
| `scene_ui::draw_page` branches `Panel::Events` (l. 644) et `Panel::Vip` (l. 648) | `scene_ui.rs` | la boucle de dessin route `Panel::Vip | Panel::Events` vers `ui_vip::draw` (main.rs l. 5614) | corps morts, y compris le repli « Avantages indisponibles » | EXT09 / EXT08 |
| `Panel::Unlocks` et `Panel::Status` → même `Screen::VillageStatus` | `scene_ui.rs` l. 300–314 | `Controls::sync` (l. 353) sort tôt si l'écran n'a pas changé | pas de reconstruction ni de remise à zéro du focus en passant de `B` à `L` | EXT07 / EXT04 |
| `ui_menu::Page::Notice` et `Page::Disclaimer` | `ui_menu.rs` l. 1241–1276 | aucune construction dans `main.rs` (0 occurrence) | `P=113`/`114`/`115` sans route client | C58 / C68 + SRC05-04 |
| `Page::Guide`/`Credits`/`Contact`/`Policy` hébergés dans `Panel::Guide` | `main.rs` l. 1727–1755 | choix de conception, pas un défaut | l'onglet `Guide` affiche indifféremment 5 contenus | C58 / EXT02 |
| `Screen::ALL` (15 écrans) | `catalog.rs` | `all_views_reachable_and_actions_bound` parcourt `layout()` seulement | le test ne garantit pas la route de production (Help, MiniGames, Options…) | VAL03 |

---

## 10. Couverture des variantes : synthèse par famille

| Famille (D2–D5) | Variantes recensées | Avec responsable | Sans responsable (fiche fille) |
|---|---:|---:|---|
| Fenêtres sans identifiant `P` | 23 (§5) | 20 | 3 (notice, flash de sauvegarde, reprise sans textures) |
| Écrans externes | 11 (§6) | 7 | 4 chemins web de `P=12` (E2–E4) |
| Popups | 10 (§7) | 7 | 2 bandeaux (P7, P8) |
| États indisponibles | 14 (§8) | 11 | 3 (cibles de menu, lecture silencieuse, textures) |
| Routes déclarées inatteignables | 7 (§9) | 6 | 1 (`Page::Notice`/`Disclaimer`) |

---

## 11. Trous de couverture → fiches filles

Quatre trous n'ont **aucun titulaire** dans la table `P` ni dans la file
active. Chacun reçoit une fiche fille sous `docs/progress/tasks/ui/suites/`:

| Fiche fille | Trou | Constats | Responsable proposé |
|---|---|---|---|
| [SRC05-01](tasks/ui/suites/SRC05-01-pages-externes-p12.md) | Pages externes de `P=12` (fiches 4, 6, 11, 12, 13) et échec silencieux de `Reading::open` | §6 E1–E4, §8 I2, I3 | EXT02 + C58 (lecture/UI), EXT12 (état indisponible) |
| [SRC05-02](tasks/ui/suites/SRC05-02-reprise-sans-textures.md) | Écran de reprise « aucune texture » (cache absent) : textes en dur, hors périmètre EXT01 | §5 #23, §8 I13 | EXT01 (mission « erreur de cache »), écart de périmètre d'écriture à trancher |
| [SRC05-03](tasks/ui/suites/SRC05-03-bandeaux-notice-sauvegarde.md) | Bandeaux `notice` et flash de sauvegarde du client : littéraux en dur, pas de propriétaire | §5 #21–22, §7 P7–P8 | EXT12 (fenêtres système) ou HUD10 (états du HUD) |
| [SRC05-04](tasks/ui/suites/SRC05-04-notices-sans-route.md) | `Page::Notice`/`Page::Disclaimer` déclarées sans route (`P=113`/`114`/`115`) | §9 | C58 / C68 + EXT02 |

Tous les autres constats ont un responsable existant (§4–§9, colonne
« Responsable ») et sont transmis sans nouvelle fiche.

---

## 12. Limites

- Aucune exécution graphique, aucun profil réel, aucune capture : les
  « résultats mesurés » sont lus dans le code et confirmés par la suite de
  tests existante (265 passés). Aucun jugement visuel, aucune métrique de
  géométrie.
- Aucune session Ghidra : les attentes proviennent des notes 64–66 et 74 ;
  les points que ces notes laissent ouverts restent ouverts (`P=19`/`30`,
  `P=29`, `P=41`/`44`/`58`, polices `0x51a…0x520`, `643ad8()`, drapeaux
  `UI+1200x`, durée `DAT_165ba00`).
- Les modules `ui_online_store` (P=29) et `ui_levelup` (P=11) sont déclarés
  et testés mais restent hors parcours de production : la preuve d'absence
  d'appelant repose sur `grep`, pas sur un test.
- Le sondage des routes de `scene_ui` ne couvre pas les tests de
  `reborn-render` ; la garantie « route déclarée ⇒ atteignable » n'existe
  que pour les 15 écrans de `layout()`.
- Les comptages de couverture `P` (116/116) mesurent la présence d'un
  titulaire, pas la conformité visuelle ni la validité des notes.

---

## 13. Prochain contrôle

1. EXT01 : trancher le périmètre d'écriture de l'écran de reprise sans
   textures (aujourd'hui hors `scene_ui.rs`) et localiser les deux messages
   via `.LANG`.
2. EXT02/C58 : chiffrer la décision sur les pages web de `P=12` (Guide
   local vs page indisponible) et rendre l'échec de `Reading::open` visible
   (bandeau ou journal).
3. EXT12/HUD10 : donner un propriétaire et des clés `.LANG` aux bandeaux
   `notice`/sauvegarde.
4. EXT04 : remplacer les libellés français en dur de `scene_ui::draw_page`
   (`Panel::Status`) par des clés `.LANG`, puis vérifier en langue longue.
5. VAL03 : rejouer au clavier les routes HUD/HUD→panneaux et vérifier
   `B`→`L` (statut→déblocages) ainsi que la restitution du focus.
6. Après chaque correction, relancer
   `bash tools/agent.sh env cargo test --locked -p reborn-app` et
   `./dev build` / `./dev smoke` si `main.rs` change.
