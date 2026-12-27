# C26 — Préparation de l'implémentation de P=12 Menu/pause (sans Ghidra)

- **Identifiant** : C26 (worktree `agent/preparation-p12`) — attribuée à
  **FreeBuff** le 27 décembre 2026. Prompt :
  `docs/prompts/c26-preparation-p12.md`.
- **Objectif** : préparer C24 (implémentation du panneau **P=12 Menu/pause**
  décodé en C23) sans ouvrir Ghidra et sans modifier de Rust :
  - inventorier l'existant qui couvre déjà le menu/pause et les écrans liés :
    `Panel::Help`/`Options`/`Guide` de `main.rs`, `scene_ui::draw_page` et
    `scene_ui::layout`, `menu.rs`, clés `MainHelp*`, `MainSettings*`,
    `MainOptions`, `MainLanguage`, `MainAbout`, `MainPrivacyPolicy`,
    `MainTermsOfUse`, `MainCustomerSupport` (citées par C21), tables ;
  - inventorier les clés `.LANG` correspondantes **présentes dans le cache
    local** (`~/iav-cache`, lecture seule) sans recopier leurs textes dans
    le dépôt ;
  - lire en lecture seule le WIP C5 de la branche `agent/menu-pause`
    (`ui_pause.rs`, commits `d7df2a5`/`214b83a`) et indiquer ce qui est
    réutilisable, ce qui est obsolète ou non compilable, et le nom de module
    recommandé pour C24 (`ui_pause.rs` ou nouveau `ui_menu.rs`) ;
  - produire `research/67-p12-preparation.md` (faits, chemins, adresses
    C21, questions à trancher par C23/C24) et
    `docs/progress/preparation-p12.md` (commandes, limites, prochaine
    action).
- **Priorité** : P1 (accélère C24 pendant que C23 est en cours)
- **Dépendances** : C21 et C22/C25 intégrées ; **aucune session Ghidra**
  (FreePi garde C23 en exclusivité). Le dossier C23
  (`research/66-panneau-ui.md`) n'est pas requis pour cette préparation.
- **Fichiers autorisés** : `research/67-p12-preparation.md`,
  `docs/progress/preparation-p12.md`.
- **Fichiers interdits** : `crates/**`, `tools/**`, `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, autres `research/**`, assets,
  captures, sauvegardes, secrets, projets Ghidra. Ne recopie aucun texte
  `.LANG` ni asset dans le dépôt.
- **Critère de fin** : deux notes sourcées, aucun fichier Rust/modifié
  ailleurs, `./dev agent check` vert, branche propre, `./dev agent finish`
  et SHA complet.
