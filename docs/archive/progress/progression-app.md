# L3 — Intégration progression et déblocages dans le client

- Base : `main` (worktree `agent/progression-app`)
- Périmètre : `crates/reborn-app/src/main.rs`,
  `docs/progress/progression-app.md`. `crates/reborn-app/Cargo.toml` inchangé
  (`reborn-core` et `reborn-formats` déjà dépendants).
- Intégration de `reborn-core::progression` (L2) dans le client :
  - Chargement des tables locales au démarrage (`load_progression_tables`) :
    `21_011` (seuils d'XP, confiance haute), `21_023` kind 14 + `21_025`
    (bonus de pièces de niveau, confiance moyenne), `21_018` (paliers de
    déblocage, `level` haute confiance), `21_002` (niveau minimum boutique,
    `flags == 0`, confiance moyenne). Tout est optionnel : sans cache, aucune
    table chargée et aucun crash (repli sur niveau/XP brut de `Game`).
  - **Niveau/XP** : `progression_state` construit un `Progression` depuis
    `Game` et la courbe `21_011` (niveau borné à `max_level`, XP incohérente
    reportée comme `Game::add_xp` sans récompense inventée). La ligne HUD
    (`xp_summary`) affiche `Niv N  XP courante/seuil (reste)` ou
    `Niv N MAX  XP …` au dernier palier.
  - **Récompenses de niveau** : `level_up_events` appelle
    `Progression::add_xp_with_rewards` avec la politique L2
    (`LevelUpPolicy`) ; `base_coins` reste `None` car la base des pièces de
    niveau n'est pas décodée dans l'APK (limite L2, aucune valeur inventée).
    La montée de niveau déclenche le son `sfx_ui_level_up`, un log et une
    bannière (`level_up_message`) : palier atteint, récompense si fournie,
    sinon rappel honnête du bonus VIP exact (`21_025` + `21_023` kind 14) ou
    de l'absence de base décodée.
  - **Déblocages d'éléments** : la boutique affiche l'état verrouillé et sa
    condition (`21_002.category` via `check_element_unlock`) dans le panneau
    et dans la ligne HUD ; un achat sous le niveau requis est refusé côté
    client avec message (`unlock_refusal_text`) au lieu d'être envoyé à la
    simulation. Les entrées en autre devise (`flags != 0`) ou sans catégorie
    restent sans verrou (condition non décodée, comme L2).
  - **Conditions de déblocage dans les écrans** :
    - panneau `DEBLOCAGES [L]` : paliers `21_018`
      (`unlock_tier_lines` + `check_unlock_tier`) avec `[x]`/`[ ]` et niveau
      requis, libellés `.LANG` (`desc_key`) si disponibles ;
    - quête active : conditions `21_003` (niveau minimum mode 2, quête
      terminée mode 1 via `IceAgeQuestStatuses`) listées avec `[x]`/`[ ]`,
      titre orange et validation globale par `check_quest_prereqs`
      (`quest_unlocked`).
  - **Sauvegarde/reprise** : le niveau et l'XP affichés proviennent de l'état
    rechargé (`progress::restore`, `IceAgePlayerVO` via `parse_player` +
    `patch_player`), déjà écrits par `persist_snapshot` ; le log de
    sauvegarde rappelle niveau et XP persistés. Aucun nouvel état persistant
    n'a été ajouté (les déblocages sont dérivés du niveau).
- Provenance et confiance : identiques à L2 (constantes du module
  `reborn_core::progression`).
- Limites :
  - Base des pièces de niveau non décodée → `LevelUp::reward` vaut `None` ;
    la bannière l'indique explicitement.
  - `21_029` (montants par niveau) toujours non appliquée (sémantique basse).
  - Les modes de prérequis non décodés (ex. mode 4) sont affichés comme
    « condition non decodee » et refusés, comme dans L2.
  - Tests synthétiques (aucun cache réel dans les tests) ; pas de vérification
    en jeu sur l'APK.
  - Le bonus VIP de niveau est affiché pour le palier VIP 0 (aucun niveau VIP
    joueur n'est résolu dans le client, `21_022` non décodé).
- Vérifications :
  - `bash tools/agent.sh env cargo test --workspace` : succès (7 nouveaux
    tests `ui_tests::*progression*`/`level_up*`/`shop_gate*`/`unlock_tiers*`/
    `quest_conditions*`/`restored_level*`).
  - `./dev agent check` : succès (clippy + tests outils, 44 tests Python OK).
- Fichiers touchés : `crates/reborn-app/src/main.rs`,
  `docs/progress/progression-app.md`.
- Prochaine vérification : capture écran avec cache réel pour la bannière de
  montée de niveau et le panneau `L`.
