Tu es l'agent de la tâche C13 « Mini-jeux en UI Reborn » (worktree agent/minijeux-reborn).
Lis dans l'ordre : AGENTS.md, crates/reborn-app/AGENTS.md, docs/orchestration.md, docs/prompts/worker.md, docs/progress/tasks/c13-minijeux-reborn.md, docs/progress/board.md, `docs/design/ui-reborn.md`, et `crates/reborn-app/src/ui_reborn.rs` (C9, intégré).
Vérifie `git status -sb`, `./dev agent conflicts --mine`, et que C9 est bien intégrée dans main (`git log main -5`).
Captures de référence : `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (hors worktree, lecture seule, ne rien copier dans le dépôt ; menu Kung Fu Scrat / `Slice Piranhas`, `Play for 1`, écran de résultat `+3`, plateau de jeu).
Objectif :
- écrans de mini-jeux (`crates/reborn-app/src/ui_minigames.rs`) avec le kit `ui_reborn.rs` : menu (cartes illustrées, coût, bouton jouer, retour) ; boucle de jeu et écran de résultat (score, récompense issue des tables locales, rejouer/retour) ;
- aucun barème inventé (cf. PC-20 : si une valeur n'est pas décodée, la masquer ou la noter « à confirmer ») ;
- HUD de partie lisible, pause, focus clavier + souris, aucun doublon texte/boutons (`[1]`/`[2]` supprimés) ;
- tests de layout et de logique de résultat aux résolutions 1280×720 et 938×522.
Périmètre autorisé : crates/reborn-app/src/ui_minigames.rs (nouveau), crates/reborn-app/src/main.rs, crates/reborn-app/src/scene_ui.rs, tests de crates/reborn-app/, docs/progress/minijeux-reborn.md.
Règles : travaille uniquement dans ce worktree (branche agent/minijeux-reborn). Ne touche jamais AGENTS.md, PROGRESS.md, Cargo.toml/Cargo.lock racine, .github/, tools/check.sh, crates/*/AGENTS.md, docs/progress/board.md, les assets, sauvegardes ou secrets. Préfixe les builds par `bash tools/agent.sh env`. Tests ciblés d'abord, puis `./dev agent check` avant remise. Commits courts par responsabilité, puis consigne résultat/commandes/tests/limites dans docs/progress/minijeux-reborn.md, lance `./dev agent finish` et communique le SHA complet, les chemins touchés et les tests exécutés. N'intègre pas toi-même dans main. Sous-agents internes lecture seule uniquement.
