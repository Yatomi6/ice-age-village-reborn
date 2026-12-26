# Prompt agent — R17 « Audit des chaînes d'interface et de la couverture `.LANG` du client »

Tu es l'agent de la tâche R17 (worktree `agent/audit-libelles-client`), sous la
coordination de l'orchestrateur. Ne lance pas d'orchestration.

Lis : `AGENTS.md`, `docs/prompts/worker.md`, `docs/progress/tasks/r17-audit-libelles-client.md`,
`docs/design/ui-reborn.md`, `docs/design/ui-reborn-ecrans.md`,
`docs/design/ui-reborn-libelles.md`, `tools/ui_reborn_labels.py`,
`crates/reborn-app/src/ui_reborn.rs`, `crates/reborn-app/src/main.rs` (repérage
des appels `label(...)` / `ui.lang`), `crates/reborn-app/src/scene_ui.rs`.

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Exécute uniquement R17 (pas d'accès Waydroid, pas d'`adb`, pas de Ghidra) :

- écris `tools/audit_ui_lang.py` (Python stdlib uniquement) : scanne
  `crates/reborn-app/src/*.rs`, extrait les littéraux des appels d'interface,
  sépare clés `.LANG` et chaînes codées en dur, produit Markdown + JSON par
  fichier/écran ; option `--lang-dir` pour croiser avec le cache local
  (`~/iav-cache/lang/`, facultatif) et signaler les clés sans texte FR/EN ;
  option `--root` pour les tests synthétiques ; aucun cache requis pour les
  tests ;
- rédige `docs/design/ui-reborn-audit-langues.md` : comptages, chaînes en dur
  restantes classées (à localiser / techniques : `?`, jetons, identifiants),
  clés `.LANG` introuvables, écarts avec `docs/design/ui-reborn-libelles.md`,
  recommandations pour C11, C12, C13, C14, C15, C16, C5, C6, C7 ; aucune clé
  ni valeur de gameplay inventée ;
- ajoute `tools/test_infra_audit_ui.py` (tests synthétiques, sans cache réel) ;
- consigne résultat, commandes, tests et limites dans
  `docs/progress/audit-libelles-client.md`.

Périmètre autorisé : les 4 fichiers listés dans la fiche. Ne touche jamais au
code Rust, `crates/`, `Cargo.*`, `AGENTS.md`, `PROGRESS.md`,
`docs/progress/board.md`, `.github/`, `tools/check.sh`, aux assets, aux
sauvegardes, aux secrets ni aux captures. C10 (`ui_shop.rs`) arrivera sur
`main` après intégration : l'outil doit lire les fichiers présents sans liste
d'écrans fixe.

Tests : `bash tools/agent.sh env python3 -m unittest
tools/test_infra_audit_ui.py` puis `bash tools/agent.sh env ./dev agent
check`. Commits courts par responsabilité. Termine par `./dev agent finish` et
donne le SHA complet, les chemins touchés et les tests exécutés.
