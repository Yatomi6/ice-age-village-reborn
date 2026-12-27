# 67 — Préparation de C24 : panneau P=12 Menu/pause

Synthèse documentaire de la tâche C26 (27 décembre 2026), **sans Ghidra** et
sans changement de code. Base : `main` après C25, worktree
`agent/preparation-p12`. Sources : code de `crates/reborn-app/src/`,
[64](64-ui-panneaux.md) (C21), [65](65-ui-socle.md) (C22),
[63](63-hud-code.md) (C19), [30](30-interface-1to1.md),
`docs/design/ui-reborn-ecrans.md` §6, `docs/design/ui-reborn-libelles.md`
§3.8, cache local `~/iav-cache` en lecture seule et branche
`agent/menu-pause` lue par `git show`/`git diff`.

Niveau de confiance : **élevée** = lu dans le code ou une table ; **M** =
association logique ; **B** = piste. Aucun texte `.LANG` n'est recopié ici :
seuls des **noms de clés** et leur présence sont indiqués. Aucune constante de
layout n'est inventée : seul le dossier C23 (`research/66-panneau-ui.md`)
fournit les valeurs décodées de P=12.

## 1. Faits C21 sur P=12 (à ne pas extrapoler)

Extraits de [64 §3](64-ui-panneaux.md), colonne `P=12` et §2/§4/§5 :

| Fait | Valeur | Confiance |
|---|---|---|
| Entrée de dispatch | `562200` (adresse Ghidra = vaddr ELF + `0x100000`) | élevée |
| Corps | 4000 instructions (plafond de parcours, tronqué) | fait de méthode |
| Bras de sous-table | 200 (ordre de grandeur, débord possible sur la table voisine, §6) | moyenne |
| Rôle | Menu principal / pause + console debug | élevée |
| Clés référencées | `MainHelp`, `MainSettings`, `MainAbout`, `MainPrivacyPolicy`, `MainTermsOfUse`, `MainCustomerSupport`, `DEBUG CONSOLE`, `Quest Cheat` | élevée (chaînes du corps) |
| Ouverture | `497640(ui, 0x0c)` depuis le callback HUD i=91, suffixe `Menu` (`49e3a4` ferme 14 panneaux puis ouvre) | élevée |
| Fermeture | `4bcc38` traite `0x0c`/`0x12` → musique `m_title` et nettoyage (`641ec0`, `7f2360`) | élevée |
| API appelées | `497640`, `4bcc38`, tableau à ~200 bras | élevée |
| À confirmer | isoler les sous-bras debug ; bornes de la grande table ; chaînes partagées avec d'autres panneaux (§6) | — |

Le même identifiant `0x0c`/`0x12` est aussi cité pour le titre/menu principal
par [30 §3.1] et `MAIN_MENU_PANELS` (`main.rs` l. 1240). La carte C21 ne
prouve pas que les ~200 bras sont tous des entrées visibles : une partie
relève probablement de la console debug et de branches partagées. C23 doit
trancher la liste exacte des entrées, leur ordre et leur cible.

Écrans voisins cités par [64 §3] (identifiants `P` distincts de 12, pas des
clés `.LANG`) :

| P | Rôle C21 | Clés C21 (noms) | Confiance |
|---|---|---|---|
| 27 | Choix de langue | `MainLang_Title` | élevée |
| 46 | Options audio | `MainVFX`, `MainSound` | élevée |
| 18 | Menu communauté / Gameloft | `MainGameloftConnect`, `MainCustomerSupport`, `MainNews`, `MainMoreFreeGames`, `MainForum` | élevée |
| 25 / 108 | Contact / support (et variante) | `Contact_Contact_Menu_Title` | élevée |
| 26 | Politique Gameloft | corps délégué à `61dc74` → `Android_IAPL_GameloftPolicy_Pub` | moyenne |
| 34 | Crédits | corps délégué à `61e5f0` → `MainCredits_Title` | élevée |
| 39 | Quitter / réessayer | `MainQuit`, `MainRetry` | élevée |
| 91 | Aide / écran précédent | `MainButtonPrevious` | moyenne |
| 112 | Alertes glands | `MainAlerts_Acorn_Confirmation`, `MainOnLabel`, `MainOffLabel` | élevée |

Autres faits structurels utiles : [64 §4] indique que `4bcc38` traite aussi
`0x0d`/`0x15`/`0x1d` → `552ddc(ui, 0)`, `0x13` → `552ddc` + drapeau
`+0x1200e`, `0x1c` → `6439e8`/`7715fc`, `0x59` → clavier virtuel. Hors P=12
mais utile pour la pile de fermeture.

## 2. Existant menu / pause / options / aide dans le client

### 2.1 Écrans et panneaux actuels

| Écran / panneau | Fichier(s) et fonctions | Entrée / raccourci / bouton | Clés `.LANG` utilisées | État |
|---|---|---|---|---|
| `Panel::Help` (menu / aide) | `main.rs` `enum Panel` l. 1376 ; `scene_ui.rs` `layout(Help)` l. 187, `draw_page` l. 495 ; `ui_reborn::close_disc` | HUD `hud.menu` (haut droite) → `Screen::Help` (`scene_ui` l. 130) ; raccourci `H` (`SHORTCUTS` l. 399) ; bouton de page `page_close()` (l. 105) ; `Action::Back` | titre `MessageHUD_Tools_Menu` ; liens internes avec libellés client codés en dur (`Aide`, `Options`, `Boutique`, etc.) ; bouton `Retour` | Client, grille de raccourcis, approximatif |
| `Panel::Guide` (aide) | `menu.rs` `Menu::load` lit les entrées `.LANG` `MainHelp_*_Content` + `*_Title` ; `Menu::guide` pagine ; `scene_ui::draw_page` l. 476 ; `main.rs` l. 4063–4071 (flèches haut/bas = rubrique) | raccourci `F1` ; bouton `Aide` depuis Help ; retour `Échap` → `Panel::Help` (l. 3736) | `MainHelp`, `MainHelp_<suffixe>_Title` / `_Content` (82 clés `MainHelp`) | Client ; **ne lit pas `21_026`** dans le client actuel |
| `Panel::Options` | `scene_ui::draw_page` l. 477–494 ; `main.rs` l. 4033–4060 (audio + langue) et l. 5327 (`controls.enable("minus"/"mute"/"plus")`) | raccourci `F7` ; bouton `Options` depuis Help ; touches `F8` (mute), `-`/`=` (volume), `R` (bascule langue 0/1 via `menu.load`) ; boutons `minus`/`mute`/`plus`/`language` | titre `MainOptions` ; lignes `MainSounds`, `MainLanguage` ; `MainSounds` aussi via `scene_ui::caption` | Client, volume et langue en texte ; pas de valeur persistée ici |
| Menu de pause de mini-jeu | `ui_minigames.rs` `draw_pause`, `Selection::MinigamePause/Resume/Quit`, `main.rs` l. 4232/4383 (`Échap`/`M`/`P`) | `Échap` ou `M` en partie de mini-jeu | clés `Minigame_*` (hors P=12) | Écran distinct, ne pas confondre avec P=12 |
| `Panel::Status`, `Vip`, `Events`, etc. | modules dédiés | raccourcis dédiés | hors P=12 | À exclure du câblage P=12 sauf liens décidés par C23 |

Aucun panneau de pause du village n'existe aujourd'hui dans `main.rs` :
l'écran le plus proche de P=12 est la combinaison
`Help`/`Guide`/`Options` + le raccourci `Échap` qui ouvre `Panel::Help` quand
aucun panneau n'est ouvert (`main.rs` l. 3744–3753).

### 2.2 Correspondances HUD actuelles (à réconcilier avec P=12)

- `scene_ui::HUD_ACTIONS` (l. 111–117) : `MessageHUD_Tools_Menu` → `Screen::Options`.
- `scene_ui::layout(Village)` (l. 130) : `hud.menu` (coin haut droite) → `Screen::Help`.
- Dans l'original, le bouton HUD i=91 (`MessageHUD_Tools_Menu`) ouvre **P=12
  (`0x0c`)** via `49e3a4` → `497640(ui, 0x0c, 0, 1)` ([64 §4], élevée). Les
  deux zones Reborn sont donc des conventions client à remplacer ou à unifier
  selon C23/C24.

### 2.3 Points de câblage `main.rs` / `scene_ui.rs` impactés par C24

| Emplacement | Rôle | Impact C24 |
|---|---|---|
| `main.rs` l. 1376 `enum Panel` | 12 variantes actuelles | Ajouter la variante P=12 (ou réutiliser une entrée) ; mettre à jour `Panel::screen()` (`scene_ui` l. 226–240) et tous les `match` exhaustifs |
| `main.rs` l. 1240 `MAIN_MENU_PANELS` | `[0x0c, 0x12]` pour la transition titre/audio | Ne pas confondre avec l'ouverture en jeu ; vérifier l'usage (`transition_screen(0x0c)` l. 3398) |
| `main.rs` l. 1590/1613 `toggle_panel`/`close_panel` | ouverture/fermeture avec `sfx_ui_open`/`close`/`back` et `panel_fade` | Réutiliser ces helpers ; un seul `Option<Panel>` = pas de pile : une pile interne P=12 devra vivre dans le module |
| `main.rs` l. 3175, 3410, 3568, 4494, 4779, 5356 `panel_shown` | verrou d'une image, clic monde, dessin du panneau | Le panneau P=12 doit respecter le même verrou et bloquer le monde/les raccourcis |
| `main.rs` l. 3680 `panel_target` | raccourcis `SHORTCUTS` (`scene_ui` l. 399) : `H`, `F1`, `F7`, `P`, `G`, `N`, `O`, `K`, `V`, `E`, `B`, `L` | Ajouter/retirer un raccourci exige `scene_ui::key(action)` (l. 434) et le test `all_views_reachable_and_actions_bound` |
| `main.rs` l. 3713–3760 gestion `Escape` | ferme les sous-états, sinon `Guide`/`Options` → `Help`, sinon `close_panel`, sinon **ouvre `Panel::Help`** | Piège principal : `Échap` ouvre déjà `Help` depuis le village ; le WIP C5 l'utilise pour ouvrir la pause ; C23 doit dire si `Échap` ouvre P=12 (voir §4) |
| `main.rs` l. 4033–4060 `Some(Panel::Options)` | `F8`, `-`, `=`, `R`, `menu.load`, `menu.audio` | Si `Options` est remplacé par l'entrée P=12, conserver ces effets et la sauvegarde/affichage `menu.audio` |
| `main.rs` l. 4063–4071 | navigation haut/bas Guide/Achievements/Vip | Maintenir la navigation de la rubrique d'aide ou la déplacer dans le module |
| `main.rs` l. 4849–4852 | `Panel::Help/Guide/Options` → `scene_ui::draw_page` | Brancher le nouveau module à la place de `draw_page` pour P=12 |
| `main.rs` l. 5327 `controls.enable` | active les boutons `minus/mute/plus` si audio présent | À étendre au panneau P=12 (sons/options) |
| `main.rs` l. 5356 | n'appelle pas `controls.draw` pour `Shop/Collections/Quests/Nursery/Vip/Events` | Si P=12 dessine ses lignes/hitboxes, l'ajouter à cette exclusion ou utiliser `Rows`/`Selection` |
| `main.rs` l. 5239–5240 | utilise `Panel::Help` comme clé de `hits.clicked` pour la carte mini-jeux | Vérifier que ce n'est pas couplé au menu |
| `main.rs` l. 5605–5650 | `tutorial.draw(&lang)` et `tutorial.handle_input()` en fin de boucle | L'ordre de dessin/d'entrée (tutoriel vs panneau) doit être décidé |
| `scene_ui.rs` `layout`/`caption`/`key` | boutons, libellés, touches des écrans génériques | Si P=12 devient un écran `Screen::*` dédié, étendre `Screen::ALL` (`reborn-render`) et les tests |

### 2.4 Tests existants concernés

Dans `crates/reborn-app/src/scene_ui.rs` :

- `all_views_reachable_and_actions_bound` (l. 707) : parcourt toutes les
  `Screen::ALL` (15 écrans), exige un raccourci pour chaque `Action::Open` et
  `controls.sync` vers la cible ;
- `hud_action_keys_click_margins_and_keyboard_agree` (l. 738) : vérifie
  `HUD_ACTIONS`, dont `MessageHUD_Tools_Menu` → `Screen::Options` ;
- `hud_priority_and_back_preserve_focus` (l. 775) : passe par
  `Panel::Shop`/`Panel::Help` ;
- `controls_project_and_cycle_in_both_directions` (l. 807) ;
- `secondary_close_matches_escape` (l. 827) : liste `Vip`, `Help`, `Guide`,
  `Options`, `Status`, `Events`, `Achievements`, `Unlocks` et vérifie le clic
  sur `page_close()` ;
- `minigame_scene_has_no_duplicate_shortcut_buttons` (l. 649) ;
- `localized_controls_and_hud_numbers` (l. 666) : `Action::Back sur Help` →
  `MainResume`, `Open(Options)` → `MainOptions`.

Dans `main.rs`, aucun test ne couvre directement `Panel::Help/Guide/Options` ;
les tests proches sont `lang_format_substitutes_tokens_and_masks_missing_values`,
`missing_loc_key_uses_generic_localized_label`,
`fade_uses_reborn_render_panel_transition`, `hud_footer_and_long_labels_fit_both_windows`,
`hud_viewport_scales_measured_boxes`. Les valeurs `MainHelp_Resources_*`
sont utilisées par `lang_icon_key` (l. 1250–1256) et les tests de formatage ;
ne pas les casser.

## 3. Clés `.LANG` et tables du cache local (lecture seule)

Fichiers présents : `~/iav-cache/lang/22.pak_000.bin` … `22.pak_015.bin`
(16 blobs, ~13 783–13 784 clés chacun ; `000` = anglais, `001` = français).
Tables présentes : les 31 tables `21_000.bin` … `21_030.bin` dans
`~/iav-cache/tables/`.

### 3.1 Clés liées à P=12 et aux écrans voisins (noms seulement)

Toutes les clés suivantes sont **présentes dans `22.pak_000.bin` et
`22.pak_001.bin`** (vérifiées par lecture du cache) :

- **Menu/pause C21** : `MainHelp`, `MainSettings`, `MainAbout`,
  `MainPrivacyPolicy`, `MainTermsOfUse`, `MainCustomerSupport`.
- **Entrées de menu (C5/design §6)** : `MainResume`, `MainOptions`,
  `MainLanguage`, `MainQuit`, `MainReset`, `MainResetGameConfirmation`,
  `MainSounds`, `MainSound`, `MainSoundEffects`, `MainMusic`,
  `MainNotifications`, `MainConnect`, `MainVFX`, `MainIGM`, `MainSkipTut`,
  `MainPromoCode`, `MainRestore`, `MainDownload`.
- **Retour / navigation** : `MainHelp_Button_Back`, `MainButtonPrevious`,
  `MainOKLabel`, `MainOnLabel`, `MainOffLabel`, `MainYes`, `MainNo`.
- **Crédits / contact** : `MainCredits_Title`, `MainCredits_Text`,
  `Contact_Contact_Menu_Title`, `Contact_Contact_Menu_Address`,
  `Contact_Contact_Menu_Email` ; familles `Contact_country_*` (38) et
  `Contact_phone_number_*` (38), 79 clés `Contact_*` au total.
- **Aide** : 82 clés `MainHelp_*` (dont `MainHelp_Button_Back`,
  `MainHelp_Category_GeneralInterface`, `MainHelp_Category_WorldMap`,
  `MainHelp_Category_InGamePurchase`, `MainHelp_Category_IAP`,
  `MainHelp_Category_IAP2` ; famille `MainHelp_Resources_*` : 17 clés).
- **Langue** : `MainLang_Title` (P=27), `MainLanguage`.
- **Divers liés** : `MainGLCloud_Title`, `MainGLCloud_Help`,
  `MainNoInternetConnection`, `Android_Exit_Confirm`,
  `MainContinue_Playing_Button`, `MainWait_Button`, `MainRetry`, `MainSkip`,
  `MainDiscard`, `MainLater`, `MainAlerts`, `MainAlerts_Acorn_Confirmation`,
  `Android_IAPL_GameloftPolicy_Pub`.

Clés probées **absentes** de `22.pak_000.bin` (à ne pas utiliser comme
repli par erreur) : `MainContact`, `MainSupport`, `MainTerms`,
`MainPrivacy`, `MainCredits`, `MainSettings_Advanced`,
`MainHelp_Resources_AnimalFeed_Content` (seule `MainHelp_Resources_AnimalFeed_Title`
est présente dans cette famille).

Les 16 blobs existent, mais seul `000`/`001` sont chargés par `menu.rs` ;
la liste des endonymes de langue n'est pas dans `.LANG` (voir §5).

### 3.2 Tables `21_0xx` liées

| Table | Cache | Taille / compteur LE | Parseur Rust | Sémantique |
|---|---|---|---|---|
| `21_026` | présente | 31 592 o / 576 enregistrements | `reborn_formats::tables_extra::parse_21_026` → `HelpTableRecord` (`leading`, `text_a`, `text_b`, `after_text`, `value_bits`, `trailing`) | layout élevé, sens des champs bas ([40](40-tables-restantes.md)) ; lignes d'aide ; **non lue** par le client actuel |
| `21_021` | présente | 16 320 o / 330 enregistrements | `parse_21_021` → `OpaqueTable` (compteur + payload) | crédits/textes UI ; champs non décodés ([06](06-xor32.md), [08](08-tables.md)) |
| `21_027` | présente | 2 544 o / 37 enregistrements | `parse_21_027` → `OpaqueTable` | contacts support par pays ; champs non décodés |
| `21_010` | présente | liste noire de mots en clair | `wordlist_extract.py` | hors interface (filtre de chat) |
| autres `21_000`…`21_030` | présentes | — | selon parseur | aucune table ne contient de layout d'écran ([30](30-interface-1to1.md) §2) |

`menu.rs` lit actuellement `21_022` et `21_024` (VIP) et construit les
rubriques d'aide à partir des clés `.LANG` `MainHelp_*_Content`/`_Title`,
pas depuis `21_026`. C24 devra choisir, avec C23, la source réelle des
rubriques (`21_026` ou `.LANG`).

## 4. État du WIP C5 (`agent/menu-pause`)

Branche lue en lecture seule (`git show agent/menu-pause:...`,
`git diff main...agent/menu-pause`), worktree non modifié.

- **Commits** : `d7df2a5` « WIP C5: travail Copilot interrompu (ne compile
  pas) » puis `214b83a` « WIP C5: reprise orchestrateur (corrections et
  câblage Échap, à vérifier) ».
- **Base** : `d29b0b0` (27/12 06:58, « Intègre C15 et attribue C5 à
  Copilot »), soit avant C20/C22/C25. `main` a avancé de 9 commits sur
  `main.rs` (536 lignes modifiées) et de 844 lignes sur `ui_reborn.rs`.
- **Fichiers** : `crates/reborn-app/src/ui_pause.rs` (667 lignes, nouveau) et
  `crates/reborn-app/src/main.rs` (+72/−4).
- **Compilation vérifiée** : copie isolée par `git archive agent/menu-pause`
  dans `/tmp/p12-wip` + `CARGO_TARGET_DIR=/tmp/p12-check-target`,
  `cargo check -p reborn-app --locked` → **OK** (2 avertissements `dead_code`
  préexistants dans `ui_tutorial`). Le WIP compile donc sur sa propre base,
  mais n'a pas été rebasé sur `main`.
- **Conflit probable** : `git apply --check` du diff `main.rs` de la branche
  sur l'arbre `main` courant échoue (`patch does not apply`, hunks de l. 25
  et suivants). Le chevauchement `main.rs` est aussi signalé par
  `./dev agent conflicts --mine` depuis l'ancêtre `d29b0b0`.

### 4.1 Contenu de `ui_pause.rs`

- `PauseState` avec booléen `open`, pile `stack`, écran courant parmi 12
  (`Main`, `Help`, `Options`, `Language`, `Credits`, `Contact`, `Settings`,
  `Sounds`, `Notifications`, `Connect`, `ResetConfirm`, `QuitConfirm`),
  sélection, focus, index de langue, options booléennes son/notifications.
- Entrées `MAIN_KEYS` (11) : `MainResume`, `MainHelp`, `MainOptions`,
  `MainLanguage`, `MainAbout`, `MainSettings`, `MainSounds`,
  `MainNotifications`, `MainConnect`, `MainReset`, `MainQuit`.
- Clés `.LANG` utilisées par le module : `MainResume`, `MainHelp`,
  `MainOptions`, `MainLanguage`, `MainAbout`, `MainSettings`, `MainSounds`,
  `MainNotifications`, `MainConnect`, `MainReset`, `MainQuit`,
  `MainCredits_Title`, `Contact_Contact_Menu_Title`, `MainHelp_Button_Back`.
- Navigation clavier : `Échap` = retour (dépile, sinon ferme) ;
  `Tab`/`Bas`/`Droite` = suivant ; `Haut`/`Gauche` = précédent ;
  `Entrée`/`Espace` = activer. Souris : clic sur une ligne = activer ; clic
  hors panneau = retour. Sons : `sfx_ui_open`, `sfx_ui_back`,
  `sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_denied`, `m_title` au quitter.
- Layout **spéculatif** (aucune provenance C21/C23) : voile plein écran,
  panneau à 30 %/12 %/40 %/76 % de l'écran, en-tête, lignes de hauteur
  bornée 44–56 px, gap 8 px, marges 10 %/64 px/16 px.
- Données lues : `21_021` et `21_027` via `printable_keys` (extraction
  générique de chaînes imprimables du payload, non décodée), `21_026` via
  `parse_21_026` (12 premières lignes), 16 blobs de langue listés par
  présence de fichier ; endonymes de langue **codés en dur** (16 constantes,
  confiance basse déclarée dans le commentaire).
- Actions : changement de langue réel via `reborn_formats::lang::parse_lang` ;
  `ResetConfirm` refusé faute de backend décodé ; `QuitConfirm` renvoie
  `PauseUpdate::Quit` → `window::quit()`.
- Tests : 4 tests internes (`printable_keys_keep_unique_table_keys`,
  `pause_stack_closes_with_focus_reset`, `language_table_has_one_endonym_per_blob`,
  `main_entries_use_documented_keys_only`).
- Câblage `main.rs` du WIP : `mod ui_pause;`, `PauseState::new(&cache)`,
  ouverture sur `Échap` si aucun popup/quête/mini-jeu/panneau/complétion/
  tutoriel, blocage entrée monde, rechargement des rubriques d'aide à chaque
  changement de langue, `pause.draw(&lang)` après le tutoriel.

### 4.2 Réutilisable / à écarter pour C24

**Réutilisable comme idée (pas comme code)** :

- structure de pile `Échap` → dépiler → fermer ;
- énumération des 16 blobs `lang/22.pak_NNN.bin` par existence de fichier et
  chargement via `reborn_formats::lang::parse_lang` ;
- noms de sons `sfx_ui_*` et `m_title` ; liste de clés candidates comme
  checklist de présence (toutes vérifiées ci-dessus) ;
- approche de tests sans cache (pile, clés, langues).

**À écarter au profit du dossier C23** :

- tout le layout en pourcentages/pixels et les tailles de lignes ;
- les écrans `Options`/`Settings`/`Sounds`/`Notifications`/`Connect`/
  `ResetConfirm`/`QuitConfirm` et leurs enchaînements non décodés ;
- les endonymes de langue codés en dur ;
- `printable_keys` sur `21_021`/`21_027` (heuristique non décodée) ;
- la supposition que `Échap` ouvre P=12 (voir §5) ;
- le diff `main.rs` (ancien, non applicable, remplacé par C22/C25).

### 4.3 Recommandation de module

**Créer un module dédié `crates/reborn-app/src/ui_menu.rs`** pour C24, plutôt
que de reprendre `ui_pause.rs` :

1. convention C22 ([65 §1]) : un panneau décodé = un module `ui_<nom>.rs` ;
   P=12 est le menu/pause `0x0c`, le nom `ui_menu` reflète le panneau décodé ;
2. `ui_pause.rs` porte 12 écrans et un layout inventés, ancrés sur une base
   ancienne (`d29b0b0`) et un diff `main.rs` qui ne s'applique plus ; le
   reprendre ferait hériter C24 de choix non validés par C23 ;
3. garder `agent/menu-pause` gelé comme référence de lecture ; si
   l'orchestrateur veut plus tard récupérer des idées, les reporter après C23
   dans `ui_menu.rs` ;
4. le câblage `main.rs` restera minimal (module + appel + entrée), revu par
   l'intégrateur, comme pour `ui_hud.rs`.

## 5. Questions à trancher par C23 et pièges pour C24

### 5.1 À fournir par C23 (`research/66-panneau-ui.md`)

1. Entrée(s) réelle(s) de P=12 (`497640(ui,0x0c)` depuis le bouton HUD i=91,
   et/ou `Échap` ?). Les captures R7 après `Échap` ne montrent pas de menu
   ([48](48-validation-restants.md) l. 52, [50](50-validation-post-r7.md)
   l. 59/68 : image identique au village) : ne pas supposer `Échap` sans
   preuve.
2. Liste exacte et ordre des entrées visibles parmi les ~200 bras ; sous-bras
   debug (`DEBUG CONSOLE`, `Quest Cheat`) à isoler ou masquer.
3. Positions, tailles, hitboxes, polices, images/fonds et sprites de chaque
   entrée et sous-écran ; transitions et voile d'assombrissement.
4. Comportement de chaque entrée (ouvre P=27/46/18/25/34/39/91/26 ?,
   confirmation, retour titre, fermeture) et sons associés.
5. Source des rubriques d'aide (`21_026` vs clés `MainHelp_*_Content`) et
   signification des champs `21_021`/`21_026`/`21_027`.
6. Fermeture `4bcc38` cas `0x0c`/`0x12` : conditions du retour `m_title` et
   nettoyage `641ec0`/`7f2360` ; « fermer 14 panneaux » avant ouverture.

### 5.2 Pièges de câblage

- **`Échap` ambigu** : aujourd'hui `Échap` depuis le village ouvre
  `Panel::Help` (`main.rs` l. 3744–3753) ; le WIP C5 y branche la pause ; la
  capture R7 n'observe aucun menu. Décider une seule logique et mettre à jour
  `secondary_close_matches_escape` / `hud_priority_and_back_preserve_focus`.
- **Pile retour** : `main.rs` n'a qu'un `Option<Panel>` et
  `Controls::sync` remplace la scène ; une pile de sous-écrans P=12 doit
  rester interne au module (comme `ui_quests::QuestFlow` ou `PauseState`) et
  exposer une mise à jour de haut niveau.
- **`Screen::ALL` et `all_views_reachable_and_actions_bound`** : ajouter une
  variante `Screen` exige de mettre à jour `reborn-render` (catalogue),
  `scene_ui::layout`, `caption`, `key` et le test ; sinon garder P=12 en
  `Panel` sans nouvelle `Screen`.
- **Exclusions de dessin** : `ui_tutorial` est dessiné après les panneaux et
  consomme l'entrée ; `quest_flow` et `completion` sont modaux ; `arcade_open`
  (touche `M`) a son propre `draw_pause` ; `Panel::Vip | Events` utilisent
  leur propre rendu et `hits`. Ne pas dessiner P=12 par-dessus ces états sans
  décision C23.
- **`panel_shown` et `Rows`** : garder le verrou d'une image, `action.is_none()`
  et `fx.alpha >= 1.0` pour les hitboxes ; ajouter P=12 à l'exclusion de
  `controls.draw` (l. 5356) si le module gère ses propres boutons.
- **Clés partagées** : `MainHelp_*` sert déjà à Guide et `lang_icon_key` ;
  `MessageHUD_Tools_Menu` sert au HUD ; ne pas casser leurs tests/consommateurs.
- **Audio/état Options** : l'effet `F8`/`-`/`=`/`R` et `menu.audio` doivent
  rester fonctionnels ; éviter deux sources de vérité pour volume/langue.
- **Pas de texte en dur** : `scene_ui::layout` a encore des libellés client
  codés en dur (`Aide`, `Options`, `Retour`, etc.) ; le nouveau module doit
  passer uniquement par `.LANG` + `localized`/`format_lang`.
- **Concurrence** : ne pas toucher `main.rs` hors câblage minimal ; vérifier
  `./dev agent conflicts` avec `agent/menu-pause` avant remise.

## 6. Tableau de correspondance écran actuel → éléments décodés attendus

| Écran / élément actuel | Fait C21 / source | Attendu pour C24 (fourni par C23) | Confiance actuelle |
|---|---|---|---|
| `Panel::Help` (grille de raccourcis) | P=12 ouvert par HUD i=91, `0x0c`, clés `Main*` | Menu/pause décodé P=12 avec ses entrées réelles | rôle P=12 élevé ; layout inconnu |
| `hud.menu` + action `Menu` | `HUD_ACTIONS` → `Options`, `hud.menu` → `Help` (client) | Un seul déclencheur aligné sur `497640(ui,0x0c)` | client, à réconcilier |
| `Panel::Guide` (`MainHelp_*`, F1) | Aide `MainHelp_*`, table `21_026` ([30 §4]) | sous-écran d'aide de P=12 ou panneau P=92/91 selon C23 | moyenne |
| `Panel::Options` (`MainOptions`, F7) | P=46 audio (`MainVFX`, `MainSound`), P=27 langue (`MainLang_Title`) | entrées/écrans dédiés si P=12 les ouvre | moyenne |
| Crédits / contact (absents) | P=34 crédits (`MainCredits_Title`), P=25/108 contact, `21_021`/`21_027` | écrans si listés par C23 | élevée sur les IDs, basse sur le contenu |
| Quitter / réinitialiser (absents) | P=39 (`MainQuit`, `MainRetry`), `MainReset`, `Android_Exit_Confirm` | comportement exact (retour titre `m_title`, confirmation) | moyenne/basse |
| Console debug (`DEBUG CONSOLE`, `Quest Cheat`) | chaînes du corps P=12 | à isoler ou exclure (sous-bras debug) | élevée sur la présence |
| `MAIN_MENU_PANELS` (`0x0c`/`0x12`) | titre/menu, musique `m_title` ([30 §3.1]) | ne pas modifier sans vérifier le rôle partagé | élevée sur l'ID, moyenne sur le rôle |
