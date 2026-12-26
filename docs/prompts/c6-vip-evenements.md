Tu es l'agent de la tâche C6 « VIP, IAP, bonus quotidien et événements » (worktree agent/vip-evenements).
Lis dans l'ordre : AGENTS.md, crates/reborn-app/AGENTS.md, docs/orchestration.md, docs/prompts/worker.md, docs/progress/tasks/c6-vip-evenements.md, docs/progress/board.md, `docs/design/ui-reborn.md` (R12), et `crates/reborn-app/src/ui_reborn.rs` (C9).
Vérifie `git status -sb`, `./dev agent conflicts --mine`, et que C1 et C9 sont bien intégrées dans main (`git log main -5`).
Captures de référence : `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (hors worktree, lecture seule, ne rien copier dans le dépôt).
Objectif, avec le kit `ui_reborn.rs` (UI Reborn, pas de pixel-diff) :
- remplacer l'affichage brut `V` / `E` / `Info` (PC-07) : mapper `VIP_*` (52), `MessageIAP_*` (46), `MessageDaily*` (29), `MainComm*`, `MainLiveOps*` vers les clés `.LANG` ou des libellés localisés documentés (provenance/confiance) ; description localisée dans `Info` (nom/description `21_001`/`21_002`, pas `ani_* sprite/anim`) ;
- écran VIP avec niveau joueur déduit, paliers et progression (tables `21_022`, `21_023`, `21_024`, `21_025`, `21_019`) ;
- états IAP distincts (achat, annulé, terminé, échec connexion) sans paiement réel inventé ;
- bonus quotidien réclamé/non réclamé persisté (`IceAgeDailyBonus`) ;
- événements localisés (`21_014`/`21_016`/`21_017`), titre et description ;
- survol/appui/focus, hitbox 44 px, molette si liste ; ne figer aucun champ numérique non décodé, le noter « à confirmer ».
Périmètre autorisé : crates/reborn-app/src/main.rs, crates/reborn-app/src/scene_ui.rs, crates/reborn-app/src/ui_reborn.rs (si extension du kit strictement nécessaire), crates/reborn-render/src/**, crates/reborn-core/src/**, crates/reborn-formats/src/** (+ tests), docs/validation/09-vip-iap-evenements.md, research/30-interface-1to1.md, research/54-vip-evenements.md, docs/progress/vip-evenements.md.
Règles : travaille uniquement dans ce worktree (branche agent/vip-evenements). Ne touche jamais AGENTS.md, PROGRESS.md, Cargo.toml/Cargo.lock racine, .github/, tools/check.sh, crates/*/AGENTS.md, docs/progress/board.md, les assets, sauvegardes ou secrets. Préfixe les builds par `bash tools/agent.sh env`. Tests ciblés d'abord, puis `./dev agent check` avant remise. Commits courts par responsabilité, puis consigne résultat/commandes/tests/limites dans docs/progress/vip-evenements.md, lance `./dev agent finish` et communique le SHA complet, les chemins touchés et les tests exécutés. N'intègre pas toi-même dans main. Sous-agents internes lecture seule uniquement.
