# SRC01 — Carte des routes et des appelants

Enquête et recette du 28 décembre 2026, base `c37d67e9bab81ed96e650e070a44c7c8e0465df8`,
branche `agent/ui-src01`, worktree isolé. Code client **en lecture seule** ; seul ce
fichier est écrit. Travail sans Ghidra et sans capture.

Statuts employés dans les tableaux : **intégré** (présent dans le code de la base),
**accessible** (atteignable par le parcours réel du client), **testé** (couvert par un
test exécuté), **inconnu** (aucune preuve dans les sources disponibles).

## Décisions

- Suivre `scene_ui::village_controls` jusqu'au panneau réellement dessiné puis jusqu'à
  son retour au village, en lisant `scene_ui.rs` et `main.rs` (plus `ui_hud.rs` pour les
  boîtes et `ui_menu.rs` / `ui_vip.rs` pour les retours).
- Ne rien corriger : chaque défaut reproductible est décrit avec son propriétaire de la
  file UI (`docs/progress/board.md`). Un comportement dont l'équivalent d'origine n'est
  pas prouvé reste un **point ouvert**, sans le présenter comme conforme ni non conforme.
- Aucune comparaison ni estimation sur capture ; les seules mesures sont le code et les
  assertions des tests existants.

## Fichiers lus

- `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/developpement.md`,
  `docs/orchestration.md`, `docs/progress/tasks/ui-src01.md`,
  `docs/progress/tasks/ui/COORDINATION.md`, `docs/progress/board.md` (en-tête, vagues 1–4,
  lignes des fiches citées).
- `research/75-audit-dossiers-ui.md`, `research/64-ui-panneaux.md`,
  `research/65-ui-socle.md`, `docs/progress/ui-src04.md`.
- `crates/reborn-app/src/scene_ui.rs` (intégral), `crates/reborn-app/src/main.rs`
  (boucle cliente, entrées, panneaux, tests UI), `crates/reborn-app/src/ui_hud.rs`
  (HudLayout, `controls`, `element states`), `crates/reborn-app/src/ui_menu.rs`
  (retours), `crates/reborn-app/src/ui_vip.rs` (fermeture), `crates/reborn-render/src/scenes/mod.rs`
  (`Scene::click`), `.gitignore`, `tools/infra/guard.py`.

## Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git rev-parse HEAD` | `c37d67e9bab81ed96e650e070a44c7c8e0465df8` |
| `git status --short` / `git status -sb` | propre, branche `agent/ui-src01` |
| `./dev agent conflicts --mine` | `0 shared path(s)`, code de sortie 0 |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | **265 passed, 0 failed, 1 ignored** |
| `bash tools/agent.sh env cargo test --locked -p reborn-app scene_ui::` | 20 passed, 1 ignored (`project_table_links`, cache optionnel) |
| `bash tools/agent.sh env cargo test --locked -p reborn-app ui_tests::` | 32 passed, 0 failed |
| `./dev guard` | sortie 0 (index limité à la note) |
| `./dev agent finish` | **échec** dans `tools/check.sh` (`python3 tools/infra/links.py`) : `PROGRESS.md: missing local link '../../dev/null'`. Lien cassé présent dans la base, hors périmètre d'écriture (PROGRESS.md en lecture seule) ; worktree propre et `0 shared path(s)` avant l'arrêt. |

`./dev build` et `./dev smoke` n'ont pas été lancés : aucune modification du client
n'est faite (la fiche ne les demande que dans ce cas). Aucun cache, profil, asset ou
trace n'a été créé dans le dépôt.

## Route commune (de l'action au panneau et au retour)

1. `scene_ui::village_controls(hud, state) -> Vec<(Bounds, Action)>` (scene_ui.rs:127)
   zippe `HudLayout::controls(state)` (ui_hud.rs, boîtes logiques hauteur 640) avec une
   liste d'actions construite dans le même ordre. 7 entrées de base, +1 journal si
   `goals_open`, +5 actions si `tools_open`.
2. Deux tests de clic coexistent :
   - **souris réelle** : `Controls::read` (scene_ui.rs:390) appelle `village_hit`
     (scene_ui.rs:148) en pixels physiques, bornes incluses, priorité au dernier
     contrôle dessiné (`.rev()`), et exige que le point d'appui (`origin` du geste,
     physique) et la position de relâchement désignent la même action ;
   - **focus clavier** : `village_layout` (scene_ui.rs:195) projette les mêmes boîtes en
     scène 938×522 ; `F6` cycle, `Entrée`/`Espace` active (`Scene::activate`).
     `Scene::click` (reborn-render) utilise des bornes semi-ouvertes, contrairement à
     `village_hit`.
3. `main.rs` calcule `action` seulement si `!locked && !popup && !quest_modal && !arcade_open`
   (main.rs:4010–4028). `locked` inclut tutoriel actif, `ui_menu::transition_locked` et
   `panel != panel_shown`.
4. `Action::Command("hud_goals"|"hud_tools")` est traité dans le `match` (main.rs:4032) :
   bascule `HudState.goals_open` / `tools_open` (ui_hud.rs:60–90), son `sfx_ui_expand`
   ou `sfx_ui_retract`. `F9`/`F10` alimentent les mêmes commandes (main.rs:4015).
5. **Toute `Action::Open(écran)` n'ouvre pas le panneau directement** : elle est
   reconvertie en touche virtuelle par `scene_ui::key(a)` dans la fermeture `pressed`
   (main.rs:4070), puis `scene_ui::panel_target(pressed)` (main.rs:4181) retrouve le
   `Panel`, et `toggle_panel` (main.rs:1579) l'ouvre. Une action dont
   `scene_ui::key` renvoie `None` est silencieusement ignorée.
6. `controls.sync(panel, arcade_open)` (main.rs:5157) mappe `Panel::screen()` vers
   l'écran ; le panneau est dessiné à main.rs:5484 (`panel_shown`), les boutons de nav
   non spécialisés par `Controls::draw` (main.rs:6191). À l'ouverture d'un panneau,
   `hud_state.close_drawers()` est appelé (main.rs:3970).
7. **Retour** : `Échap` ou `Action::Back` → `pressed(Escape)` → `close_panel`
   (main.rs:1602) ou `ui_menu::back` (Options/Guide). `panel_shown` reste affiché
   pendant la transition puis est remis à `None` quand `panel_fade` n'est plus visible
   (main.rs:3827). `controls.sync(None, false)` restaure `Screen::Village` avec
   `village_layout` et le `hud_state` courant (tiroirs refermés, voir C4).

## Tableau 1 — Entrées de `village_controls`

Boîtes logiques (hauteur 640) ; « clavier » = touche produite par `scene_ui::key(action)`.
Toutes les entrées exigent : écran village, aucun panneau ouvert, `!locked` (pas de
tutoriel, pas de transition de panneau, `panel == panel_shown`), pas de popup, pas de
dialogue de quête, pas d'arcade. Les clics passent tous par `village_hit`.

| # | Entrée (bounds) | État requis en plus | Action produite | Clavier | Panneau → écran | Fonction de dessin (site) | Retour | Branche morte / repli — statut |
|---|---|---|---|---|---|---|---|---|
| 1 | `hud.vip` (fiche 67) | — | `Open(Vip)` | V | `Panel::Vip` → `Screen::Vip` | `ui_vip::draw` (main.rs:5617) | Échap → `close_panel` ; bouton interne `Selection::Close` → `ui_vip::on_click` → `close_panel` | Bras `Panel::Vip` de `draw_page` (scene_ui.rs:648) inatteignable. **Intégré, accessible, testé** (clic/focus/touche dans `scene_ui`). |
| 2 | `hud.coins_plus` (fiche 6) | — | `Open(Shop)` | P | `Panel::Shop` → `Screen::Shop` | `ui_shop::draw_shop` (main.rs:5497) | Échap / `Selection::Close` → `close_panel` | Aucune distinction de devise ; **converge avec l'entrée 3**. **Intégré, accessible, testé**. |
| 3 | `hud.acorns_plus` (fiche 11) | — | `Open(Shop)` | P | `Panel::Shop` → `Screen::Shop` | `ui_shop::draw_shop` (main.rs:5497) | idem entrée 2 | idem entrée 2. **Intégré, accessible, testé**. |
| 4 | `hud.menu` (fiche 74) | — | `Open(Help)` | H | `Panel::Help` → `Screen::Help` | `ui_menu::draw` (main.rs:5558) | Échap / `MenuTarget::Close` → `ui_menu::activate` (panneau `None`) ; `back_target(Help)=None` | `Controls::read` renvoie `None` pour `Screen::Help` (scene_ui.rs:398) : clavier propre `ui_menu` (`Down/Up/Enter`, main.rs:4588). Cibles `ui_menu::MenuTarget` sans écran Reborn : son/journal seulement. **Intégré, accessible, testé**. |
| 5 | `hud.avatar` (fiche 95) | — | `Open(VillageStatus)` | B | `Panel::Status` → `Screen::VillageStatus` | `scene_ui::draw_page` (branche `Status`, main.rs:5560) + `Controls::draw` pour les boutons | Échap / bouton `Retour` (`Action::Back`) → `close_panel` | Titre de repli `MessageVillageStatus_Title` sinon « Village » ; textes de page en dur (voir C5). Association avatar→statut de confiance M (ui_hud.rs, `research/68`). **Intégré, accessible, testé** ; identité d'origine **inconnue**. |
| 6 | `hud.goals` (fiche 52) | — | `Command("hud_goals")` | F9 | pas un panneau : bascule `goals_open`, reconstruit la scène au cadre suivant | `ui_hud::draw_hud` | second clic/F9 referme ; Échap referme les tiroirs (main.rs:4215) | Tiroir fermé : le journal (entrée 8) n'est pas enregistré (`hud_controls_exclude_closed_drawer_actions`). **Intégré, accessible, testé**. |
| 7 | `hud.stuff` (fiche 79) | — | `Command("hud_tools")` | F10 | bascule `tools_open`, active les entrées 9–13 | `ui_hud::draw_hud` | idem entrée 6 | Tiroir fermé : centre d'une action renvoie `None` (`hud_actions_hidden_when_drawer_closed_and_priority_decoded`). **Intégré, accessible, testé**. |
| 8 | `hud.journal` (265×78 au-dessus de GOALS) | `goals_open` | `Open(Quests)` | G | `Panel::Quests` → `Screen::Quests` | `ui_quests::draw_goals` (main.rs:5515) | Échap / `Selection::Close` → `close_panel` | `Controls::read` renvoie `None` pour `Screen::Quests` (scene_ui.rs:421) : clics par `Rows`. **Intégré, accessible, testé**. |
| 9 | `hud.actions[2]` — Collection (fiche 83) | `tools_open` | `Open(Collections)` | O | `Panel::Collections` → `Screen::Collections` | `ui_shop::draw_collections` (main.rs:5535) | Échap / `Selection::Close` → `close_panel` | `Controls::read` renvoie `None` pour Collections. Marge de recouvrement verticale avec Breeding : Collection est **sous** Shop et Breeding (priorité C6). **Intégré, accessible, testé**. |
| 10 | `hud.actions[1]` — Breeding (fiche 85) | `tools_open` | `Open(Nursery)` | N | `Panel::Nursery` → `Screen::Nursery` | `ui_nursery::draw_nursery` (main.rs:5524) | Échap / `Selection::Close` → `close_panel` (+ `nursery_detail=false`) | Recouvrement : Breeding est au-dessus de Collection, sous Shop. **Intégré, accessible, testé**. |
| 11 | `hud.actions[0]` — Shop (fiche 87) | `tools_open` | `Open(Shop)` | P | `Panel::Shop` → `Screen::Shop` | `ui_shop::draw_shop` (main.rs:5497) | idem entrée 2 | Même panneau que les boutons de monnaie (C3). **Intégré, accessible, testé**. |
| 12 | `hud.actions[4]` — Menu (fiche 91) | `tools_open` | `Open(Help)` | H | `Panel::Help` → `Screen::Help` | `ui_menu::draw` (main.rs:5558) | idem entrée 4 | Même destination que `hud.menu` (entrée 4). **Intégré, accessible, testé**. |
| 13 | `hud.actions[3]` — Social (fiche 99) | `tools_open` | `Open(Achievements)` | K | `Panel::Achievements` → `Screen::Achievements` | `ui_achievements::draw_achievements_page` (main.rs:5550) | Échap / bouton `Retour` → `close_panel` | **Amis → Succès** (voir C2). **Intégré, accessible, testé** (le test fixe la redirection). |

Ordre de priorité des 5 actions (dessin et `village_hit` `.rev()`) : Collection,
Breeding, Shop, Menu, **Social au-dessus**. Les marges verticales se recouvrent
(`hits[0]` 91–186, `hits[1]` 181–273, `hits[2]` 269–361, `hits[3]` 357–449,
`hits[4]` 442–534 en logique 640) ; le test ne vérifie que Breeding/Collection.

## Isolement — Amis et les deux boutons de monnaie

### Amis (entrée 13)

- Entrée : `hud.actions[3]` (fiche 99), clé `.LANG` `MessageHUD_Tools_Social`,
  libellé dessiné par `ui_hud::draw_hud` (boucle `HUD_ACTIONS`, ui_hud.rs).
- Action : `Action::Open(Screen::Achievements)` (`HUD_ACTIONS[3]`, scene_ui.rs:120).
- Clavier : `K` (`SHORTCUTS`, scene_ui.rs:541) → `panel_target` → `Panel::Achievements`.
- Panneau dessiné : `ui_achievements::draw_achievements_page` (main.rs:5550) ; le
  libellé de l'entrée reste « Social » alors que l'écran est « Succès ».
- Aucune branche sociale ni écran Amis n'existe ; c'est un **repli local**, non une
  équivalence. `research/75` indique « destination sociale indéterminée ; la
  redirection locale vers les succès ne prouve aucune équivalence ».
- Propriétaire : **SOC01** (prérequis SRC08, SRC01) ; préservation d'une entrée
  Succès explicite à coordonner avec **EXT05**.

### Boutons de monnaie (entrées 2 et 3)

- `hud.coins_plus` (fiche 6, (680,11) 33×34, hit sans élargissement) et
  `hud.acorns_plus` (fiche 11, (854,11) 33×34) produisent **la même**
  `Action::Open(Screen::Shop)`, la même clé `P`, le même `Panel::Shop` et le même
  `ui_shop::draw_shop`. Le commentaire de `village_controls` note « 6/11 → mode 0/1
  boutique (attribution par devise M, client : Shop pour les deux) ».
- Aucune information de devise (pièces / glands) n'est transmise : `shop_cat` et
  `shop_detail` conservent la valeur courante, rien ne présélectionne l'onglet ou le
  mode. Le test `hud_action_keys_click_margins_and_keyboard_agree` impose déjà que les
  deux boîtes renvoient `Open(Screen::Shop)`.
- Propriétaire : **HUD06** (monnaies et boutons associés) avec **BOUT01/BOUT02** pour
  le mode/onglet de la boutique.

## Tableau 2 — Constats

| ID | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance | Propriétaire |
|---|---|---|---|---|---|---|---|---|
| C1 | Toutes les `Action::Open` de `village_controls` | `main.rs` fermeture `pressed` (4070), `scene_ui::panel_target` (4181) | `scene_ui::key` (562) puis `panel_target` (556) | Table `SHORTCUTS` (scene_ui.rs:541), statique | Une action = un panneau, une seule action par cadre | Les 8 écrans `Open` distincts (10 entrées `Open` + 2 `Command` dans `village_controls`) ont un couple `(écran → touche → Panel)` exact, couvert par `all_views_reachable_and_actions_bound` ; **aucun test main.rs** ne couvre le passage `pressed`/`panel_target` ; une `Open` sans entrée `SHORTCUTS` (ou `Panel::Unlocks` exclu de `key`) est ignorée sans trace | Élevée (code + test) | Intégrateur / GEO04 |
| C2 | Amis, `hud.actions[3]` (fiche 99) | `village_controls` (scene_ui.rs:141) | `HUD_ACTIONS[3]`, `ui_achievements::draw_achievements_page` | Constante `HUD_ACTIONS` (scene_ui.rs:112) ; clé `MessageHUD_Tools_Social` | Destinations Amis et Succès distinctes ou repli explicite | Le clic, le focus et la touche `K` ouvrent tous `Panel::Achievements` ; aucun écran social n'existe dans le client. Test `hud_action_keys_click_margins_and_keyboard_agree` confirme `Social → Achievements` | Élevée (route) ; **inconnue** (destination d'origine) | SOC01, SRC08, EXT05 |
| C3 | `hud.coins_plus` et `hud.acorns_plus` | `village_controls` (scene_ui.rs:132–133) | `Action::Open(Screen::Shop)`, `ui_shop::draw_shop` | `HudLayout::coins_plus` / `acorns_plus` (fiches 6/11, élevées ; hit à 0) ; `shop_cat` (main.rs) | Deux entrées distinctes par devise ou mode boutique documenté | Même action, même clé `P`, même panneau, `shop_cat` inchangé ; les deux `village_hit` renvoient `Open(Shop)` aux centres (test) | Élevée (code) ; moyenne sur le mode d'origine (commentaire « M ») | HUD06, BOUT01/BOUT02 |
| C4 | Toute entrée ouvrant un panneau (sauf 6/7) | `main.rs` changement de panneau (3969–3971) | `HudState::close_drawers` (ui_hud.rs:85) | `hud_state` (main.rs:3455) | Retour au village avec l'état des tiroirs ? **Inconnu** | À l'ouverture d'un panneau, `goals_open` et `tools_open` sont remis à `false` ; au retour, `village_layout` est reconstruit avec les tiroirs fermés et leurs entrées non enregistrées | Élevée (code) ; **inconnue** (comportement d'origine, aucune source) | HUD09/HUD10 |
| C5 | Avatar `hud.avatar` (fiche 95) | `village_controls` (scene_ui.rs:130) | `scene_ui::draw_page` (branche `Panel::Status`, scene_ui.rs:620–648) | `game.level/xp/coins/acorns`, `objects.len()`, `sess.achievements()` ; titres et libellés en dur | Textes visibles via `.LANG` uniquement (convention 65 §1.3) | Les lignes « Niveau … XP … », « Pièces … Glands … », « Objets … Succès … » sont des `format!` littéraux français ; seul le titre utilise `MessageVillageStatus_Title` | Élevée (code) | EXT04 |
| C6 | Boutons de nav et actions du tiroir droit | `village_controls` (scene_ui.rs:141) ; `HudLayout::controls` | `village_hit` `.rev()` / `Scene::click` | Marges `HudLayout::hit` (±2, +10 en X pour fiches 52/79/83/85/87/91/99) | Priorité décodée 83<85<87<91<99, dernière dessinée au-dessus | Ordre inversé de `[2,1,0,4,3]` = Social > Menu > Shop > Breeding > Collection dans les recouvrements ; le test ne couvre que Breeding au-dessus de Collection, pas Social/Menu ni Shop/Breeding | Élevée (code) ; **partielle** (tests) | GEO04, HUD09 |
| C7 | `hud.vip`, `hud.avatar`, `hud.menu`, coins/acorns | `village_hit` (scene_ui.rs:148) | `HudLayout::legacy_controls` (ui_hud.rs:355) | `HudLayout.zoom_out/zoom_in/fullscreen` (héritage C9/C20) | Commandes de diagnostic hors P=0 | Repli atteignable seulement si `state.diagnostics` (`show_debug_hud`, F2, main.rs:3985) ; jamais par le parcours normal. `Controls::draw` ignore aussi les nœuds village (`continue`, scene_ui.rs:461) | Élevée (code) | HUD10 / Intégrateur |
| C8 | `Action::Open` sans touche associée | `main.rs` fermeture `pressed` (4070) | `scene_ui::key` (562) | Table `SHORTCUTS` | Toute action de panneau doit être atteignable | Si `key(a)` vaut `None`, aucune touche de `pressed` n'est vraie : pas de panneau, aucun journal. `Panel::Unlocks` est explicitement exclu de `key` (seul le raccourci direct `L` l'ouvre) | Élevée (code) | Intégrateur |
| C9 | Panneaux `Status` et `Achievements` | `main.rs:6191` `Controls::draw` | `Controls::draw` (scene_ui.rs:452) | `layout(Screen)` (scene_ui.rs:225) | Boutons de nav dessinés et cliquables | Le bouton `Retour` (`Action::Back`) déclenche la branche `pressed(Escape)` → `close_panel` ; test `secondary_close_matches_escape` couvre le clic sur `page_close()`, pas le trajet complet jusqu'à `close_panel` | Élevée (code + test partiel) | GEO04 / VAL |
| C10 | Bras morts de `draw_page` | `main.rs:5560` (seuls `Status` et `Options` appellent) | `scene_ui::draw_page` (595) | `Panel::Help`, `Panel::Vip`, `Panel::Events` (scene_ui.rs:626–652) | Un seul chemin de dessin par panneau | Les bras `Help`, `Vip`, `Events` de `draw_page` ne sont jamais atteints en production ; Vip/Events sont dessinés par `ui_vip::draw`, Help par `ui_menu::draw` | Élevée (code) | EXT08/EXT09 / Intégrateur |

## Branchements attendus (transmission à l'intégrateur)

Aucun branchement n'est proposé par SRC01 dans cette remise. Pour les suites
propriétaires :

- **SOC01** (Amis) : remplacer la cible de `HUD_ACTIONS[3]` (`scene_ui.rs:120`) ou
  déclarer un repli honnête ; si un nouvel écran est ajouté, prévoir
  `Panel::screen` (main.rs:1370 / scene_ui.rs:300), `scene_ui::layout`,
  `scene_ui::key`/`SHORTCUTS`, la liste des écrans spécialisés de `Controls::read`
  (scene_ui.rs:421), la liste des panneaux non dessinés par `Controls::draw`
  (main.rs:6179), le `match` de dessin (main.rs:5484) et un test de régression sur
  clic + focus + touche.
- **HUD06 / BOUT01-02** : porter la devise dans le site d'appel `village_controls` →
  `pressed`/`panel_target` → `toggle_panel` (main.rs:4181/1579), ou ajouter une
  fonction `pub(super)` dédiée ; test attendu : les deux boîtes ne produisent plus la
  même sélection et l'onglet est discrimine.
- **EXT04** : remplacer les littéraux de `scene_ui::draw_page` branche `Status`
  (scene_ui.rs:620–648) par des clés `.LANG` ; test attendu : page sans texte brut
  (analogue à `localized_controls_and_hud_numbers`).

## Limites et points ouverts

- La destination réelle du bouton Amis dans le client original est **inconnue** dans
  les sources disponibles (`research/75`, C21 §4 : chemin `4e590c` non résolu).
- Le mode/devise d'origine des boutons 6/11 est de confiance **moyenne** (commentaire
  « attribution par devise M ») ; aucune preuve d'exécution.
- Aucun essai client avec cache/profil n'a été fait : les tests tournent sans cache,
  jeux synthétiques. Les fonctions de dessin exigent `ui_font` et un cache local ;
  leur rendu réel n'est donc pas mesuré ici.
- Les sceptiques sur les textures, sprites, polices et la conformité visuelle restent
  hors de cette enquête (SRC02/SRC06 et lots suivants).
- `draw_page` contient des bras morts (C10) et `Controls::read` exclut `Screen::Help`
  du clavier F6 ; les deux sont documentés sans être corrigés.

## Prochain contrôle

1. SOC01 : décider la route Amis (repli déclaré ou écran dédié), conserver une entrée
   Succès explicite et couvrir clic + focus + raccourci par test.
2. HUD06/BOUT : discriminer les deux boutons de monnaie et vérifier la catégorie ou le
   mode d'ouverture de la boutique.
3. GEO04 : comparer `village_hit` (px, bornes incluses) avec `Scene::click` (bornes
   semi-ouvertes) sur les recouvrements Social/Menu et Shop/Breeding, y compris
   redimensionnement pendant un appui.
4. HUD10 : vérifier si le retour au village doit restaurer les tiroirs ouverts avant
   d'accepter `close_drawers` sur ouverture de panneau.
