# C26 — Préparation de P=12 Menu/pause (sans Ghidra)

Branche `agent/preparation-p12`, worktree existant (aucun `tools/agent.sh
start`). Tâche documentaire : aucun fichier Rust, outil, asset ou texte
`.LANG` recopié. Livrables : `research/67-p12-preparation.md` et cette note.

## Commandes exécutées

Toutes dans le worktree, préfixées par `bash tools/agent.sh env` quand il
s'agit du projet ou du cache :

- `git status -sb`, `./dev agent conflicts --mine` ;
- lectures ciblées de `main.rs`, `scene_ui.rs`, `menu.rs`, `ui_hud.rs`,
  `ui_tutorial.rs`, `research/63`, `research/64`, `research/65`,
  `research/30`, `research/40`, `docs/design/ui-reborn-ecrans.md` §6 et
  `docs/design/ui-reborn-libelles.md` §3.8 ;
- lecture seule de la branche C5 : `git log main..agent/menu-pause`,
  `git diff --stat/-- main...agent/menu-pause`,
  `git show agent/menu-pause:crates/reborn-app/src/ui_pause.rs` ;
- vérification de compilation du WIP dans une copie hors dépôt :
  `git archive agent/menu-pause | tar -x -C /tmp/p12-wip` puis
  `CARGO_TARGET_DIR=/tmp/p12-check-target cargo check -p reborn-app --locked`
  → OK (2 avertissements `dead_code` préexistants dans `ui_tutorial`) ;
- test d'application du diff `main.rs` du WIP sur `main` courant dans une
  copie `/tmp/p12-main` : `git apply --check` → échec (`patch does not
  apply`, hunk l. 25) ;
- lecture Python du cache `~/iav-cache` (lecture seule) : 16 blobs
  `lang/22.pak_000.bin`…`015.bin` (~13 783–13 784 clés), 31 tables
  `tables/21_000.bin`…`21_030.bin` ; présence des clés par **noms**
  uniquement (aucun texte affiché ni écrit) ; compteurs LE `21_021`=330,
  `21_026`=576, `21_027`=37 ;
- `bash tools/agent.sh env ./dev agent check` (voir ci-dessous).

## Constats

- **Existant** : le menu/pause du village n'existe pas ; `Panel::Help`
  (grille client, `H`), `Panel::Guide` (rubriques `MainHelp_*_Content`, `F1`)
  et `Panel::Options` (volume/langue, `F7`) sont les écrans proches. `Échap`
  depuis le village ouvre `Panel::Help`. Deux mappings HUD différents pointent
  vers ces écrans (`hud.menu` → `Help`, action `Menu` → `Options`) alors que
  C21 attribue l'ouverture de P=12 au callback HUD i=91 → `0x0c`.
- **P=12 (C21)** : entrée `562200`, corps tronqué 4000, ~200 bras (ordre de
  grandeur), rôle menu/pause + console debug (élevé), clés `MainHelp`,
  `MainSettings`, `MainAbout`, `MainPrivacyPolicy`, `MainTermsOfUse`,
  `MainCustomerSupport`, `DEBUG CONSOLE`, `Quest Cheat` ; fermeture `0x0c`/
  `0x12` → `m_title` et nettoyage. Les bornes et les sous-bras debug restent
  à trancher par C23.
- **Cache local** : toutes les clés citées par C21 et C5 sont présentes dans
  `22.pak_000.bin` et `22.pak_001.bin` (16 blobs au total). Absences
  probes : `MainContact`, `MainSupport`, `MainTerms`, `MainPrivacy`,
  `MainCredits`, `MainSettings_Advanced`,
  `MainHelp_Resources_AnimalFeed_Content`. Tables `21_021` (crédits, 330),
  `21_026` (aide, 576, parseur `HelpTableRecord`) et `21_027` (contacts, 37)
  présentes ; `21_026` n'est pas lue par le client actuel (`menu.rs` lit
  `.LANG`).
- **WIP C5 (`agent/menu-pause`)** : 667 lignes dans `ui_pause.rs` + 72/−4
  dans `main.rs`, base `d29b0b0` antérieure à C20/C22/C25. Il compile sur sa
  base mais son diff `main.rs` ne s'applique plus sur `main`. 12 écrans, pile
  interne, layout en pourcentages spéculatif, endonymes de langue codés en
  dur, lecture non décodée de `21_021`/`21_027` par `printable_keys` ; 4
  tests. Réutilisable comme idées (pile, blobs de langue via `parse_lang`,
  noms de sons, liste de clés) ; à écarter pour le rendu et les écrans non
  décodés.
- **Recommandation** : créer un module dédié **`ui_menu.rs`** pour C24 (un
  panneau = un module, gabarit `ui_hud.rs`, nom du panneau `0x0c`), et garder
  `agent/menu-pause` gelé comme référence.
- **Risques principaux pour C24** : sémantique de `Échap` (captures R7 sans
  menu après `Échap`, [48]/[50]), pile retour absente de `main.rs`,
  `Screen::ALL`/tests `scene_ui` (`all_views`, `secondary_close`,
  `hud_action_keys`), exclusions `ui_tutorial`/`quest_flow`/`completion`/
  `arcade_open`/`Panel::Vip|Events`, verrou `panel_shown`, clés partagées
  `MainHelp_*`.

## Limites

- Aucune session Ghidra, aucun décodage de P=12 : les positions, hitboxes,
  images, transitions et la liste réelle des sous-bras restent fournis par
  C23 (`research/66-panneau-ui.md`, non disponible pendant cette tâche).
- La compilation du WIP C5 a été vérifiée sur sa base d'origine uniquement,
  pas après rebase sur `main` ; le conflit est déduit de `git apply --check`.
- Aucune vérification visuelle ni capture (tâche documentaire).
- `./dev agent conflicts --mine` signale toujours le chevauchement historique
  `main.rs` avec `agent/menu-pause` (préexistant, hors diff C26).
  En conséquence, `./dev agent finish` s'arrête sur
  `Coordinate overlapping files before handoff` : le contrôle compare la
  branche à l'ancêtre commun `d29b0b0` avec `agent/menu-pause`, et voit
  `main.rs` modifié côté `main` depuis cet ancêtre, même si le diff C26 ne
  touche que les deux notes. Remise à coordonner par l'intégrateur.

## Tests exécutés

- `bash tools/agent.sh env ./dev agent check` : **vert** (exit 0) — build,
tests Rust verrouillés, Clippy (5 avertissements préexistants dans
`reborn-app`, aucun lié à C26) et 142 tests Python infra OK.
  Aucun fichier Rust n'a été modifié.
- `cargo check -p reborn-app --locked` sur `/tmp/p12-wip` : OK (hors dépôt).

## Prochaine action

Lire `research/66-panneau-ui.md` dès l'intégration de C23, trancher les six
questions du §5.1 de `research/67-p12-preparation.md`, puis lancer C24 :
créer `crates/reborn-app/src/ui_menu.rs` (gabarit `ui_hud.rs`, clés `.LANG`
uniquement, constantes avec provenance C23) et câbler `main.rs` au minimum
avec revue de l'intégrateur.
