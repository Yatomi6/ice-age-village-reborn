Tu es l'agent de la tâche R18 « Inventaire des libellés UI complété (suite R17) » (worktree agent/libelles-ui-complets).
Lis dans l'ordre : AGENTS.md, docs/orchestration.md, docs/prompts/worker.md, docs/progress/tasks/r18-libelles-ui-complets.md, docs/progress/board.md, docs/design/ui-reborn-audit-langues.md (R17, intégré), docs/design/ui-reborn-libelles.md (R13), tools/audit_ui_lang.py, tools/ui_reborn_labels.py.
Vérifie `git status -sb` et `./dev agent conflicts --mine`.
Objectif :
- compléter docs/design/ui-reborn-libelles.md avec les 16 clés utilisées par le code et absentes de l'inventaire (§5 de l'audit R17), avec écran et provenance (code client + cache local EN/FR) ;
- signaler les 264 clés encore non utilisées (écrans C5-C7, C12-C16 à venir) sans les supprimer ;
- corriger le rattachement écran quand le code montre un autre écran (ex. MainHelp_Resources_*) ;
- si tools/ui_reborn_labels.py produit l'inventaire, le synchroniser et garder ses tests verts ;
- relancer `python3 tools/audit_ui_lang.py --lang-dir ~/iav-cache/lang --md /tmp/r18-audit.md` (cache en lecture seule, sorties hors dépôt) et noter le comptage avant/après dans la note.
Règles de contenu : aucun texte `.LANG` recopié dans le dépôt, seules les clés et la provenance. Aucun code Rust. Pas d'accès jeu (adb/Waydroid).
Périmètre autorisé : docs/design/ui-reborn-libelles.md, docs/progress/libelles-ui-complets.md, tools/ui_reborn_labels.py, tools/test_infra_labels*.py si l'outil est touché.
Règles : travaille uniquement dans ce worktree (branche agent/libelles-ui-complets). Ne touche jamais AGENTS.md, PROGRESS.md, Cargo.toml/Cargo.lock racine, .github/, tools/check.sh, crates/*/AGENTS.md, docs/progress/board.md, les assets, sauvegardes ou secrets. Préfixe les builds par `bash tools/agent.sh env`. Lance `python3 -m unittest discover -s tools -p 'test_infra*.py'` puis `./dev agent check` avant remise. Commits courts par responsabilité, puis consigne résultat/commandes/tests/limites dans docs/progress/libelles-ui-complets.md, lance `./dev agent finish` et communique le SHA complet, les chemins touchés et les tests exécutés. N'intègre pas toi-même dans main. Sous-agents internes lecture seule uniquement.
