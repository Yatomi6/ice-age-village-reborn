# IC1 — Câblage du client : rendre visibles les modules UI intégrés

Fiche d'intégration ouverte par le coordinateur après le constat du 27 décembre
2026 : `main.rs` n'a pas été modifié depuis C28 (`16fba3c`, 13:07) alors que
C36, C37, C38, C39, C40, C41, C43, C44, C45, C48, C50, C52, C57, C58, C61,
C62, C63, C64, C72-01 et C72-02 sont intégrés. Le code livré existe et passe ses tests de module, mais reste du code
mort non appelé dans le client. Cette fiche a pour seul but de le câbler.

## Contexte autonome

Dépôt Rust *Ice Age Village Reborn* (Linux d'abord). La source de vérité est
le code/données décodées et le cache local en lecture seule. Aucune valeur ni
libellé codé en dur, aucun contenu propriétaire, aucune capture/profil/journal
dans Git. Une capture de référence n'est qu'un oracle optionnel : si elle
manque, noter « non vérifié ». Le client réel est rendu par
`crates/reborn-app/src/main.rs` ; les modules UI sont ses dépendances.

## Objectif

Câbler dans `main.rs` (et `ui_hud.rs` si nécessaire) les modules déjà intégrés
pour que leurs effets soient réellement actifs dans le client :

1. **C36 — Navigation, pile de fenêtres et saisie** (`ui_reborn.rs`)
   - Modèle : `Navigation`, `Window`, `Detail`, `Back`, `PointerEvent`,
     `PointerOutcome`, `ScreenMap`, `WorldClick`, `DRAG_THRESHOLD`.
   - Remplacer la gestion éparse (`panel: Option<Panel>`, `arcade_open`,
     `quest_flow`, `completion`, sélection/focus) par la pile `Navigation` ou
     une adaptation équivalente qui respecte la priorité
     `Popup > Quest > Arcade > Panel > Menu > village`, la capture du pointeur
     (appui dedans / relâchement dehors), molette consommée par le sommet,
     Échap en cascade (`Detail::Confirm` → `Detail::Sheet` → fenêtre → village),
     multitouch ignoré et aucune action au village derrière une fenêtre.
   - Lire `docs/progress/ui-c36.md` (section branchement) et
     `docs/progress/ui-c39.md` (section « À intégrer »).

2. **C37 — Typographie, clips et glyphes** (`ui_reborn.rs` + `ui_hud.rs`)
   - Brancher `label_scale` / `MIN_LABEL_SCALE` / `fit_label` /
     `wrap_label` / `replace_missing_glyphs` dans les appelants existants
     (`hud_label_scale` de `main.rs`, textes des panneaux, aide `menu.rs` déjà
     via `wrap_label`, corps multi-lignes).
   - Brancher `Clip` / `ClipStack` dans `ui_hud.rs` (clip de la colonne et des
     listes) et là où un clip est requis ; deux clips imbriqués doivent
     restaurer le clip initial.
   - Repli des glyphes absents : clé `.LANG` existante (`MessageQuestionMark`),
     jamais de chaîne en dur.

3. **C38 — HUD du village** (`ui_hud.rs`)
   - Utiliser `HudState::toggle_goals()`, `HudState::toggle_tools()` et
     `HudState::close_drawers()` dans `main.rs` (remplacer les bascules
     booléennes directes `hud_state.goals_open = !...`).
   - Vérifier que `HudLayout::controls`/priorité d'actions, les hauteurs
     logiques décodées, la troncature au plancher et les bornes XP sont bien
     ceux du module. Aucun double basculement par appui.

4. **C39 — Pause et reprise** (`ui_menu.rs`, `menu.rs`)
   - Utiliser `MenuOutcome`, `ExitRequest`, `back_target`, `back`,
     `transition_locked`/`input_ready`, `world_receives_input`, `focus_lost` et
     `selected_action` dans `main.rs` :
     - distinguer fermeture du menu, retour de sous-page et sortie du client ;
     - bloquer les activations et zones tactiles pendant le fondu ;
     - perdre le focus clavier sur perte de focus fenêtre ;
     - aucun clic village tant que le menu/une sous-page est ouvert.
   - Ne pas restaurer l'ancienne branche C5.

5. **C40/C41 — Boutique, confirmation et achat** (`ui_shop.rs`, `main.rs`)
   - Remplacer `PurchaseConfirm` local et `attempt_buy` par
     `ui_shop::PurchaseState` / `PurchaseSummary` / `purchase_summary` /
     `ArmedPurchase` / `PurchaseRefusal` / `PurchaseOutcome` /
     `placement_capacity`.
   - Afficher coût, solde, devise, capacité et motif de refus ; deuxième appui
     = revalidation du devis (prix/devise changé → désarmement sans débit) ;
     annulation sans débit ; double appui = une seule transaction ; échec
     d'écriture = aucun débit et état désarmé.
   - Le crédit/débit reste fait par le cœur (`reborn-core`) et la transaction
     existante ; aucune simulation dans le rendu ; aucun achat réel, aucun
     réseau. `mutations.rs` et `transaction.rs` sont en lecture seule.

6. **C43 — Collections et progression** (`ui_completion.rs`, `main.rs`)
   - Remplacer `coll_tab`, `inv_sel`, `coll_sel` par
     `ui_completion::CollectionsState` (`new`, `tab`, `toggle_tab`,
     `select_tab`, `row_selection`, `select_row`, `move_collection`,
     `clamp_collections`).
   - Faire dériver compteurs, coche/cadenas et disponibilité de récompense du
     cœur via `collection_row`/`collection_rows`, `RewardStatus`,
     `world_reward_blocked` ; remplacer `main::collection_progress` par une
     délégation à ce modèle (ne pas modifier `ui_shop.rs`, qui est en cours
     dans une autre tâche : adapter `main.rs` seul).
   - Ne pas déplacer P=30 (mapping P=13/P=19/P=30 non tranché, cf.
     `research/74-p30-preparation.md`).

7. **C44 — File de complétion** (`ui_completion.rs`, `main.rs`)
   - Remplacer `std::collections::VecDeque<Completion>` par
     `ui_completion::CompletionQueue` : `new`, `resumed` au chargement de
     session, `on_rewards` à l'attribution (le crédit reste dans le cœur),
     `notify` pour les succès, `front`, `is_empty`, `acknowledge` (Entrée/
     Espace/clic), `back` (Échap/retour), `share_target` (touche T).
   - Aucune récompense déjà prise ne revient ; deux complétions dans la même
     image produisent deux fenêtres dans l'ordre ; reprise sans rejeu.

8. **C48/C50/C52 — Monde : fiches, collecte, projets**
   (`scene_ui.rs` + `main.rs`)
   - Sélection : `scene_ui::world::Target::select` puis `resolve` à chaque
     image ; fermer la fiche à la disparition/retour ; recalcul après
     déplacement/caméra ; distinguer objet, habitat et animal.
   - Fiche : `scene_ui::world::draw_card(&Ui, &Simulation, &Catalog, &Target,
     [f32;2], &[ProjectGroup], Option<u32>)`. Préparer les groupes via
     `reborn_core::vip::project_groups(&vip_data.projects)`. `None` tant que le
     cœur ne fournit pas le niveau terminé de la cible ; aucun tarif sans
     devise établie ; données manquantes = ligne masquée ou fiche absente.
   - Collecte : `scene_ui::world::bubbles(&Game, scale, iso)` +
     `BubbleInput::default()` persistant + `read(PointerEvent, &Game, &[Bubble])`
     + `draw_bubbles` ; tri des bulles (dernier dessiné au-dessus) ; geste
     annulé si la caméra bouge ; `Activate(i)` appelle une seule fois
     `sess.collect(i, Stage::Base)` et ne joue le son/met à jour les compteurs
     qu'en cas de succès.
   - Remplacer `world_click`/`nearest_object_hit` par le nouveau chemin sans
     régression ; les panneaux/modales continuent de bloquer l'entrée village.

9. **C57/C58/C64 — Menu, paramètres, aide et identité**
   (`ui_menu.rs`, `menu.rs`, `main.rs`)
   - C57 : au démarrage, `Preferences::restore(&Path) -> io::Result<Preferences>`
     (conserver les réglages moteur si absent, signaler l'erreur) ; mapper
     `master`, `muted`, `music_gain`, `sfx_gain`, appeler
     `Preferences::stage(map, &mut Batch) -> io::Result<()>` puis
     `commit(session)` avant publication ; sélection de langue via
     `Menu::load_checked(cache, french, prédicat de couverture de police)` —
     `None` conserve les textes, `Some` reconstruit titres et fenêtres.
   - C58 : conserver `reading::Reader` ; `open(Page)` après
     `Page::content(cache, lang, topic) -> Option<String>` (`None` désactive) ;
     après `wrap_guide_body`, appeler `visible(lignes, capacité, delta) -> tranche` ;
     `back() -> bool` avant fermeture ; `request_link(disponible) -> bool` ;
     `confirm() -> Option<Page>` à consommer localement, aucun fournisseur réel.
     Tester Guide → crédits → retour et les deux contacts avec annulation.
   - C64 : depuis `Panel::Status`, alimenter `identity::Editor::edit(&str)`,
     `review(Option<usize>) -> Result<&str, Error>` avec limite en octets validée
     par le modèle, `confirm() -> Option<String>` à transmettre au cœur,
     `cancel()` au retour ; `actions(Bounds, basChamp, hautClavier) -> Option<Bounds>`
     pour le clavier virtuel, fermer le clavier si `None`. Aucun écrivain de nom
     identifié : ne pas inventer de persistance hors cœur.

10. **C61/C62/C63 — VIP, quotidien et offres externes** (`ui_vip.rs`, `main.rs`)
   - C61 : affecter `vip_screen.calendar` (`Option<EventCalendar>`) après
     `set_window(theme, DateWindow) -> bool` ; ignorer les thèmes refusés ;
     `draw_events_tab` reçoit déjà `now_ms` ; sans fenêtre active, masquer le
     décompte et conserver le catalogue.
   - C62 : si la fermeture clavier est directe dans `main.rs`, appeler
     `VipScreen::benefit_action(Selection::Close) -> bool` avant de fermer et
     ne fermer que si `false` (rejoue V → ligne → Échap).
   - C63 : brancher le parcours simulé de `ui_vip.rs` sans aucune facturation
     réelle ni accès portefeuille ; le mode hors ligne doit être visible par
     le bandeau/la fiche (`IapState`). Aucun prix inventé.

11. **C45 — Succès et déblocages** (`ui_achievements.rs`, `ui_unlocks.rs`, `main.rs`)
   - Remplacer le dessin direct par
     `draw_achievements_page(ui, sess, start, fx, debug, Option<bool>)` et
     `draw_unlocks_page(ui, tables, level, fx, start, Option<bool>)` :
     `None` affiche tout, indices bornés, remise à zéro au changement de panneau ;
     défiler/filtrer K puis L et revenir.
   - Ne pas ouvrir de panneau arbitraire pour un palier accessible tant que la
     correspondance n'est pas validée (documenter la limite).

12. **C72-01/C72-02 — Modules niveau et boutique en ligne**
   - Déclarer `mod ui_levelup;` et `mod ui_online_store;` dans `main.rs` pour
     que leurs 14 + 17 tests soient compilés et exécutés par
     `cargo test -p reborn-app`.
   - Ne créez aucune destination fictive : C72-01 (P=11) n'a pas de parcours
     normal de level-up démontré, C72-02 (P=29) s'ouvre depuis P=30 non
     implémenté. S'il n'existe pas de parcours réel sur la base, laisser les
     modules déclarés/testés et consigner le point de branchement manquant et
     la signature attendue dans la note (pas de raccourci de production).

## Périmètre d’écriture

- **Autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/ui_hud.rs`, `crates/reborn-app/src/scene_ui.rs`,
  `crates/reborn-app/src/ui_completion.rs`, `crates/reborn-app/src/ui_reborn.rs`,
  `crates/reborn-app/src/textures.rs`, `crates/reborn-app/src/ui_levelup.rs`,
  `crates/reborn-app/src/ui_online_store.rs`,
  `crates/reborn-app/src/ui_menu.rs`, `crates/reborn-app/src/menu.rs`,
  `crates/reborn-app/src/ui_vip.rs`,
  `crates/reborn-app/src/ui_achievements.rs`,
  `crates/reborn-app/src/ui_unlocks.rs`, tests associés, et
  `docs/progress/ui-integration-1.md` (les lots C45/C57/C58/C61/C62/C63/C64
  sont désormais intégrés sur la base).
- **Interdits** (branches en cours, ne pas modifier) : `ui_shop.rs`,
  `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `ui_tutorial.rs`,
  `crates/reborn-core/**`, `crates/reborn-formats/**`, `crates/reborn-render/**`,
  `Cargo.toml`, `Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`,
  `docs/progress/board.md`, CI, `docs/progress/tasks/ui/**`, `research/**`.
- Si une API manque dans un module interdit, ne pas l'inventer : adapter dans
  `main.rs` et consigner la limite dans la note.

## Vérifications obligatoires

1. `grep` de contrôle : chaque API listée ci-dessus est appelée dans
   `main.rs` (ou le point de blocage est justifié dans la note).
2. Tests de bout en bout ajoutés dans `main.rs` pour les parcours câblés :
   fermeture/retour/sortie du menu, clic village bloqué derrière une modale,
   deux complétions en file + un seul crédit, achat revalidé/annulé/écrit en
   échec sans débit, changement de cible/caméra, collecte unique.
3. `bash tools/agent.sh env cargo test --locked -p reborn-app` (tous les tests,
   dont `ui_levelup` et `ui_online_store` désormais compilés), puis
   `cargo test --workspace` si possible.
4. `./dev build`, `./dev smoke`, `./dev agent check`,
   `cargo build --release --locked -p reborn-app`.
5. Essai réel si l'affichage et le cache `~/iav-cache` sont disponibles :
   lancer `./dev run ~/iav-cache` sur profil temporaire, vérifier au minimum
   le HUD, le menu pause, la boutique, une collecte et la fiche d'un objet
   (captures hors dépôt dans `/tmp`). Sinon, consigner la limite.
6. Vérifier `.gitignore` et `tools/infra/guard.py`, indexer par chemin, relire
   `git diff --cached`, lancer `./dev guard`, commiter par responsabilité,
   lancer `./dev agent finish` et communiquer le SHA complet.

## Note de remise

`docs/progress/ui-integration-1.md` : base, liste API → appelant dans
`main.rs`, décisions, tableau des cas (attendu/observé/verdict/test), commandes
réellement lancées, échecs, limites, points restants à brancher après
intégration des lots encore en cours (`ui_shop`, `ui_nursery`, `ui_quests`).
