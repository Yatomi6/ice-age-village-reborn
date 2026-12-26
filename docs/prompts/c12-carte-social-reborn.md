Tu es l'agent de la tâche C12 « Carte du monde, voisins et social en UI Reborn » (worktree agent/carte-social-reborn).
Lis dans l'ordre : AGENTS.md, crates/reborn-app/AGENTS.md, docs/orchestration.md, docs/prompts/worker.md, docs/progress/tasks/c12-carte-social-reborn.md, docs/progress/board.md, `docs/design/ui-reborn.md`, et `crates/reborn-app/src/ui_reborn.rs` (C9, intégré).
Vérifie `git status -sb`, `./dev agent conflicts --mine`, et que C9 et C7 sont bien intégrées dans main (`git log main -5`).
Captures de référence : `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (hors worktree, lecture seule, ne rien copier dans le dépôt ; carte des villages, îles, `Visit New Village`, `Secret's Nook`, boutons d'action, badges).
Objectif :
- écran Carte du monde (`crates/reborn-app/src/ui_world.rs`) avec le kit `ui_reborn.rs` : îles/villages visitables, position du village du joueur, bouton de visite, retour, zoom/déplacement ;
- panneau social (liste des voisins / visite), état vide explicite et libellé localisé, aucune donnée réseau inventée (multijoueur reporté) ;
- libellés `.LANG`/tables locales ; icônes et états au lieu de marqueurs ;
- tests de layout et d'état (aucun voisin, village courant présent) aux résolutions 1280×720 et 938×522.
Périmètre autorisé : crates/reborn-app/src/ui_world.rs (nouveau), crates/reborn-app/src/main.rs, crates/reborn-app/src/scene_ui.rs, tests de crates/reborn-app/, docs/progress/carte-social-reborn.md.
Règles : travaille uniquement dans ce worktree (branche agent/carte-social-reborn). Ne touche jamais AGENTS.md, PROGRESS.md, Cargo.toml/Cargo.lock racine, .github/, tools/check.sh, crates/*/AGENTS.md, docs/progress/board.md, les assets, sauvegardes ou secrets. Préfixe les builds par `bash tools/agent.sh env`. Tests ciblés d'abord, puis `./dev agent check` avant remise. Commits courts par responsabilité, puis consigne résultat/commandes/tests/limites dans docs/progress/carte-social-reborn.md, lance `./dev agent finish` et communique le SHA complet, les chemins touchés et les tests exécutés. N'intègre pas toi-même dans main. Sous-agents internes lecture seule uniquement.
