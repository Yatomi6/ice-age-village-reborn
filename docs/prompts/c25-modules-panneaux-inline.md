# Prompt FreeBuff — C25 « Modules dédiés pour les panneaux inline »

Tu es l'agent **FreeBuff** de la tâche C25 (worktree `agent/panneaux-inline-ui`,
branche `agent/panneaux-inline-ui`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Cette tâche extrait les panneaux encore inline de
`main.rs` vers des modules dédiés, **sans aucun changement visuel** : les
textes, positions, couleurs, clés `.LANG`, états et hitboxes doivent rester
identiques.

## Précondition

La C22 (socle UI, `ui_hud.rs`, `research/65-ui-socle.md`) est intégrée dans
`main`. Lis les conventions avant de commencer. **N'utilise pas Ghidra** :
FreePi garde l'exclusivité Ghidra pour C21/C23.

## Mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après intégration C22). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/panneaux-inline-ui
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c25-modules-panneaux-inline.md`,
`docs/progress/board.md`, `research/65-ui-socle.md`,
`docs/progress/socle-ui.md`, `crates/reborn-app/src/ui_hud.rs` (gabarit),
`crates/reborn-app/src/ui_reborn.rs`, `crates/reborn-app/src/main.rs`
(fonctions `draw_completion`, `draw_achievements_panel`,
`draw_unlocks_panel` et leurs appels).

## Objectif

Appliquer la règle « un panneau = un module » de C22 aux trois écrans encore
dessinés dans `main.rs`.

1. **Modules dédiés** (nouveaux fichiers) :
   - `crates/reborn-app/src/ui_achievements.rs` : `draw_achievements_panel`
     (`21_005`, `IceAgeNewAchievements`, panneau `Panel::Achievements`) ;
   - `crates/reborn-app/src/ui_unlocks.rs` : `draw_unlocks_panel`
     (`21_018`, `Panel::Unlocks`) ;
   - `crates/reborn-app/src/ui_completion.rs` : `draw_completion` et
     `enum Completion` (popup collection/succès).
   Chaque module contient son dessin, ses helpers propres et ses tests. Le kit
   commun (`Ui`, `Rect`, `Effect`, `Align`, `label`, `with_alpha`, couleurs)
   reste dans `ui_reborn.rs`/`main.rs` ; ne le duplique pas et ne le modifie
   que si c'est strictement nécessaire.
2. **Visibilité minimale** : dans `main.rs`, passe en `pub(crate)` (ou
   `pub(super)`) uniquement les types/fonctions nécessaires aux modules
   (`Ui`, `Session`, `Effect`, `Completion`, `ProgressionTables`,
   `unlock_tier_lines`, etc.). Déplace dans le module concerné les helpers qui
   n'appartiennent qu'à ce panneau. Évite toute refonte plus large.
3. **Câblage minimal** : dans `main.rs`, ajoute `mod ui_achievements;`,
   `mod ui_unlocks;`, `mod ui_completion;` et remplace les appels par
   `ui_achievements::draw_achievements_panel`, `ui_unlocks::draw_unlocks_panel`,
   `ui_completion::draw_completion`. Conserve exactement les conditions
   d'appel, les arguments (dont `debug` et `Effect`), les clés `.LANG` et les
   textes de repli existants.
4. **Tests et vérification** :
   - ajoute des tests ciblés dans les modules si possible sans changer le
     rendu (par exemple helpers purs de lignes/états extraits sans modifier
     le dessin, ou garde-fous de constantes/positions) ; ne force pas une
     refonte juste pour tester ;
   - `bash tools/agent.sh env cargo test -p reborn-app --locked` (les 100
     tests app existants restent verts) ;
   - `bash tools/agent.sh env ./dev agent check` ;
   - si l'environnement le permet, construis la release, lance le client sur
     un écran virtuel avec `~/iav-cache` en lecture seule et un profil isolé,
     et prends des captures **hors dépôt** (`/home/yatomi/tmp/c25/`) de
     Succès et Déblocages avant/après. Ne commite aucune capture. Si c'est
     impossible, dis-le clairement.
5. **Note de suivi** : `docs/progress/panneaux-inline-ui.md` avec les modules
   créés, les fichiers touchés, les tests exécutés, les captures locales, les
   écarts/limites et ce que le propriétaire doit vérifier à l'écran.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_achievements.rs` (nouveau),
`crates/reborn-app/src/ui_unlocks.rs` (nouveau),
`crates/reborn-app/src/ui_completion.rs` (nouveau),
`crates/reborn-app/src/main.rs` (câblage minimal),
`crates/reborn-app/src/ui_reborn.rs` (helpers strictement nécessaires),
`docs/progress/panneaux-inline-ui.md`, tests dans ces fichiers.

Interdits : `tools/ghidra/**`, `research/**` (sauf lecture),
`docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
`AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
`crates/reborn-formats/**`, `crates/reborn-render/**`, autres modules UI
(`ui_hud.rs`, `ui_shop.rs`, `ui_vip.rs`, `ui_quests.rs`, `ui_nursery.rs`,
`ui_minigames.rs`, `ui_tutorial.rs`, `scene_ui.rs` sauf blocage strictement
nécessaire et documenté), assets, captures, sauvegardes, secrets.

## Concurrence

- **FreePi** garde l'exclusivité Ghidra (C21 puis C23) : n'ouvre pas Ghidra
  et ne modifies pas `tools/ghidra/**`.
- Ne touche pas aux autres worktrees ni à `main`.
- Un seul écrivain sur `main.rs` : toi dans ce worktree, l'intégrateur sur
  `main`. La prochaine tâche FreeBuff (C24) dépend du dossier C23 ; cette
  tâche C25 ne bloque pas C24 et ne modifie pas son périmètre futur.

## Remise

- Commits courts par responsabilité (modules, câblage, tests, note).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les tests réellement exécutés et ce qui n'a pas pu être
  vérifié à l'écran.
