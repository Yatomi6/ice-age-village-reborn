# C24 — Panneau P=12 « Menu / pause » implémenté

Branche `agent/panneau-ui-1`, worktree existant (aucun `tools/agent.sh
start`), base `0b4cb7c` (`main` courant après C23/C29). Aucune session
Ghidra ouverte. Source unique : `research/66-panneau-ui.md` (C23).

## Réalisation

- **Module dédié `crates/reborn-app/src/ui_menu.rs`** (nouveau) :
  - `MenuLayout` : boîtes des fiches bouton `0…13` (0 = retour, 1/8/9 sans
    liaison) et texte `27…37` (33 vide), avec `hitbox` exacte de C23 §8
    (`[a−2, a+w+2] × [b−2, b+h+2]`, marges 5,5 de `663d7c`) et centre
    `X = x + (L>>1)`, `Y = T + (H>>1) + Y3(12,i)` (`text_position`).
  - `MenuState` : drapeaux de visibilité `consent_visible` (fiche 5/27,
    `UI+b3e`/`641c8c()+0x31`, §8), `dlc_visible` (fiche 7/32, préférence QA
    `unlockDlcQA`/`64437c()+0x1c6`), coefficient `UI+11e84` (police de 34/36),
    sélection/focus clavier.
  - Table des **11 libellés** de C23 §6 : 10 clés `.LANG` + littéral décodé
    `DLC` (fiche 32, `1662bc4`). Polices internes `0x51a/0x51b/0x51c/0x51f`
    (`MenuFont`), couleurs/ombre de C23 §6 (blanc variante 0, ombre noire
    `(X+1,Y+1)` alpha 85, alignement centré, échelle décodée 1.0).
    Les conditions de police de 34 (`0x51a` si `UI+11e84 == 3`) et 36
    (`0x51f` si `UI+11e84 == 2`) sont implémentées.
  - Table des **14 callbacks** de C23 §8 : cible (`MenuTarget`), son
    (`callback_sound`), pages web (`is_web_page`, échec `sfx_ui_denied`).
    Visibilités : fiches 14/15/16/17/19 et 1/8/9 jamais dessinées.
  - Dessin dans l'ordre de C23 §2 : boutons `0…13` puis libellés `27…37`,
    états survol/appui/focus (`button_state`), `ui_reborn` pour le cadre, les
    boutons et la croix de retour.
  - `activate` : fiche 0 ferme P=12 (`sfx_ui_close`), fiche 2 route vers
    l'écran Options du client (`MainSettings`, son `sfx_ui_confirm`), fiche 4
    vers l'aide `Guide` (`MainHelp`, son `sfx_ui_select`). Les autres cibles
    décodées (P=15/16/17, P=25, P=34, P=41, Didomi, pages web) sont hors
    écrans Reborn : journal + son décodé, aucune invention de contenu.
- **Câblage minimal** :
  - `main.rs` : `mod ui_menu`, état `menu_state`, branche clavier du panneau
    (`flèches`/`Entrée`), remplacement du dessin `Panel::Help` par
    `ui_menu::draw`, clic `Selection::MenuAction(fiche)` →
    `ui_menu::activate`, sons décodés non doublés, exclusion de `Panel::Help`
    du dessin générique `controls.draw`.
  - `scene_ui.rs` : `Selection::MenuAction(usize)`, `Controls::read` laisse
    `ui_menu` gérer ses entrées pour `Screen::Help`, et l'action HUD
    `MessageHUD_Tools_Menu` (i=91, `49e3a4` → `497640(UI, 0x0c)`) pointe vers
    `Screen::Help` comme le bouton Menu du HUD (`H`, Échap et bouton Menu du
    HUD inchangés).
- **Tests** : 7 tests dans `ui_menu.rs` (boîtes/hitboxes/marges dans l'écran,
  clés `.LANG`/polices/constantes, visibilités, callbacks/cibles/sons,
  navigation clavier qui saute les fiches masquées, routage `activate`,
  états survol/appui/focus).

## Fichiers touchés

- `crates/reborn-app/src/ui_menu.rs` (nouveau)
- `crates/reborn-app/src/main.rs` (câblage minimal)
- `crates/reborn-app/src/scene_ui.rs` (variant `Selection`, entrées, HUD Menu)
- `docs/progress/panneau-ui-1.md` (cette note)

## Commandes et tests exécutés

Préfixe `bash tools/agent.sh env` (worktree, cache local `~/iav-cache` lu en
lecture seule, profil isolé `/home/yatomi/tmp/c24/profile`).

- `cargo test -p reborn-app --locked` : **111 réussis, 0 échec** (dont les 7
  tests `ui_menu`).
- `cargo build --release -p reborn-app --locked` : réussi.
- `./dev agent check` : voir résultat ci-dessous.
- Client release sur Xvnc `:124` (1280×720, rendu logiciel,
  `REBORN_NO_AUDIO=1`, `REBORN_SAVE` isolé), captures locales **hors dépôt**
  dans `/home/yatomi/tmp/c24/` :
  - `00-start.png` (titre) ; `01-village.png` (village avec tutoriel) ;
    `02-menu.png`, `03-menu-tuto-dismissed.png`, `04-menu.png` (P=12 ouvert) ;
  - `05-settings.png` (clic Paramètres → Options) ;
    `06-aide.png` (clic Aide → Guide) ; `07-ferme.png` (croix → village).

## Écarts et limites

- **Rectangles absolus non décodés** : `x/y/L/H` de `UI+1190[12]` sont dans
  les données de panneau, absentes du cache local et du binaire (C23 §3,
  §12.1). `MenuLayout` utilise une **disposition de repli du client** (colonnes
  de lignes à 340×28, panneau 890×378) ; chaque constante est marquée en
  commentaire `Défaut client, confiance basse`. Les formules de hitbox et de
  centre, elles, viennent de C23.
- **Polices et sprites non appariés** (C23 §10/§12.7) : aucun atlas/BSPRITE
  de bouton n'est associé ; le kit `ui_reborn` et la police bitmap du client
  sont utilisés. L'échelle décodée 1.0 ne tient pas avec la police Reborn :
  `draw` adapte à `REBORN_FONT_SCALE = 0.6` et à l'ancre `0.72` des panneaux
  existants (constante décodée 1.0 conservée et testée).
- **3 clés `.LANG` absentes du cache local** (`22.pak_000/001`) :
  `MessageDidomigate_Title` (27), `MainAccount_Deletion` (28),
  `MessageDisclaimer_CookiesPolicy` (37). Les libellés correspondants sont
  masqués (aucun texte brut), et les boutons 6 et 13 restent visibles avec
  une ligne vide, conformément aux visibilités décodées.
- **Drapeaux non résolus** : fiche 5/27 (Didomi) et fiche 7/32 (DLC QA) sont
  masquées par défaut (`MenuState::default`), car les conditions C23 ne sont
  pas évaluables dans Reborn ; activables par les champs `MenuState`.
- **Console de debug** (`UI+1200f != 0`) : non implémentée (activation non
  tracée, hors périmètre 1:1, C23 §12.8).
- **Cibles sans écran Reborn** : P=15/16/17 remplacé par l'écran Options
  existant, P=25 (contact), P=34 (crédits), P=41 (DLC), Didomi et pages web
  ne changent pas d'écran (journal + son décodé ; pages web en échec →
  `sfx_ui_denied`). Appariement bouton ↔ libellé non confirmé pour 29…37
  (confiance moyenne C23 §12.2).
- **Clavier et Échap** : la navigation `flèches` + `Entrée`/`Espace` est une
  convention client (aucune preuve C23) ; `Échap` conserve le comportement
  Reborn (ouvre P=12 depuis le village, le ferme ensuite avec `sfx_ui_back`).
  Le bouton 0 et les sons d'ouverture/confirmation suivent C23.
- **Fondu** : la transition reste celle de `Fade`/`Transition::PANEL`
  (220 ms, provisoire) ; la durée réelle `DAT_165ba00` n'est pas résolue.

## À vérifier par le propriétaire à l'écran

1. Disposition réelle des fiches P=12 (relever `UI+1190[12]` ou capturer
   l'original) et remplacer la disposition de repli.
2. Libellés manquants après complément du cache `.LANG`, et appariement
   exact bouton ↔ libellé.
3. Apparence des boutons/sprites d'origine et police interne `0x51a…0x51f`.
4. Comportement réseau des pages web (4, 6, 11, 12, 13) et cibles P=25/34/41.
5. Durée du fondu d'ouverture.

## Contrôle final

Voir le journal de remise : `bash tools/agent.sh env ./dev agent check` et
`./dev agent finish`. `./dev agent conflicts --mine` signale toujours le
chevauchement historique `main.rs` avec `agent/menu-pause` (préexistant, déjà
noté par C22/C23/C26) ; la remise est à coordonner par l'intégrateur.
