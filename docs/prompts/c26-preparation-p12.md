# Prompt FreeBuff — C26 « Préparation de l'implémentation de P=12 Menu/pause »

Tu es l'agent **FreeBuff** de la tâche C26 (worktree `agent/preparation-p12`,
branche `agent/preparation-p12`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Cette tâche est une **préparation documentaire
sans Ghidra et sans changement de code** : elle accélère C24, l'implémentation
du panneau **P=12 Menu/pause** qui sera décrite par le dossier C23
(`research/66-panneau-ui.md`, encore en cours chez FreePi).

## Mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après intégration C25). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/preparation-p12
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.
**N'utilise pas Ghidra** : FreePi en a l'exclusivité pour C23.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c26-preparation-p12.md`,
`docs/progress/board.md`, `research/64-ui-panneaux.md` (fiche P=12 et
priorité), `research/65-ui-socle.md` (conventions, gabarit `ui_hud.rs`),
`research/63-hud-code.md` (méthode C19 et format des fiches),
`docs/progress/panneaux-inline-ui.md` (C25, module par panneau), et le code :
`crates/reborn-app/src/main.rs` (`Panel::Help`, `Options`, `Guide`, clés
`MainHelp*`/`MainOptions`/`MainLanguage`), `scene_ui.rs` (`draw_page`,
`layout`), `menu.rs`, `ui_hud.rs`, `ui_tutorial.rs`, `ui_vip.rs`.

## Objectif

Rassembler tout ce que C24 devra connaître avant de remplacer l'écran
approximatif de P=12, sans inventer aucune constante de layout ni de logique
(seul C23 fournit les valeurs décodées).

1. **Existant menu/pause et écrans liés** :
   - liste les écrans et panneaux actuels concernés (`Panel::Help`,
     `Panel::Options`, `Panel::Guide`, éventuel menu de pause), leurs
     fichiers/fonctions, raccourcis clavier, boutons et clés `.LANG`
     utilisées ;
   - relève dans `main.rs`/`scene_ui.rs` les points de câblage et les tests
     existants (`secondary_close`, `all_views`, etc.) qui pourraient être
     impactés par C24 ;
   - relève les faits exacts de `research/64-ui-panneaux.md` pour P=12
     (entrée, clés `MainHelp`, `MainSettings`, `MainAbout`,
     `MainPrivacyPolicy`, `MainTermsOfUse`, `MainCustomerSupport`, table de
     sous-branches, chaînes partagées) sans extrapoler.
2. **Clés `.LANG` du cache local (lecture seule)** :
   - vérifie la présence dans `~/iav-cache` des clés `.LANG` liées à P=12 et
     aux écrans aide/options/langue/à propos/confidentialité/conditions/
     support (liste des clés présentes/absentes seulement) ;
   - indique les tables `21_0xx` liées (aide `21_026` citée par C22, etc.)
     et leur disponibilité dans le cache ;
   - **ne recopie aucun texte `.LANG` dans le dépôt** : seulement les noms de
     clés et leur présence.
3. **WIP C5 (`agent/menu-pause`)** :
   - lis en lecture seule la branche `agent/menu-pause` (par ex.
     `git show agent/menu-pause:crates/reborn-app/src/ui_pause.rs` et le
     diff `main...agent/menu-pause`), sans changer de branche ni modifier
     ce worktree ;
   - résume : ce que fait `ui_pause.rs` (écrans, layout, clés `.LANG`,
     tests), son état (compilation, base Git ancienne, conflits probables
     avec `main.rs`), ce qui est réutilisable pour C24 et ce qui est à
     écarter au profit du dossier C23 ;
   - recommande un nom de module pour C24 : réutiliser `ui_pause.rs` (si le
     WIP est repris) ou créer un module dédié `ui_<nom>.rs`, en justifiant.
4. **Questions et risques pour C24** : liste courte de ce que C23 doit
   trancher (positions, hitboxes, images/fonds, transitions) et des pièges de
   câblage (retour Échap/pile, focus clavier, exclusion `Vip`/`Events`,
   `ui_tutorial`, `quest_flow`, `panel_shown`).
5. **Livrables** :
   - `research/67-p12-preparation.md` : synthèse sourcée (chemins, clés,
     faits C21 avec confiance) et tableau de correspondance
     écran actuel → éléments décodés attendus ;
   - `docs/progress/preparation-p12.md` : commandes exécutées, constats,
     limites, prochaine action pour C24.

## Périmètre fichiers

Autorisés : `research/67-p12-preparation.md`,
`docs/progress/preparation-p12.md`.

Interdits : `crates/**`, `tools/**`, `docs/prompts/**`,
`docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
`PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
`tools/check.sh`, `crates/*/AGENTS.md`, autres `research/**`, assets,
captures, sauvegardes, secrets, projets Ghidra, textes `.LANG` recopiés.

## Concurrence

- **FreePi** garde l'exclusivité Ghidra pour C23 (`agent/dossier-panneau-ui`)
  et n'est pas dérangé par cette tâche ; ne modifie pas son worktree.
- Ne touche pas au worktree `menu-pause` ni aux autres worktrees ; lecture
  Git uniquement (`git show`/`git diff`).
- N'intègre pas dans `main`.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` doit rester vert (docs
  seulement, aucun Rust modifié).
- Vérifie qu'aucun texte `.LANG`, capture, asset ou pseudocode brut n'entre
  dans le dépôt ; `git status -sb` propre.
- Commits courts par responsabilité (dossier, note).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les tests exécutés et ce qui n'a pas pu être vérifié.
