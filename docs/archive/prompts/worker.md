# Prompt — agent productif (worktree `agent/<tache>`)

Tu es l'agent de la tâche indiquée. Travaille uniquement dans son périmètre.

1. Lis `AGENTS.md`, l'`AGENTS.md` de la crate concernée, `docs/orchestration.md`,
   `docs/progress/board.md` et ta fiche `docs/progress/tasks/<tache>.md`.
2. Vérifie `git status -sb` et `./dev agent conflicts --mine`.
3. Exécute la tâche : modifications data-driven, provenance et niveau de
   confiance de chaque valeur (fonction, table, métadonnée ou test).
   Pour toute fiche UI, même historique, suivre [la règle UI](../progress/tasks/ui/COORDINATION.md).
   Lire le [bilan des sources UI](../../../research/75-audit-dossiers-ui.md). Ne pas rouvrir Ghidra et suivre docs/validation/visuel.md pour les fiches UI.
4. Préfixe les lancements par `bash tools/agent.sh env` (profil isolé). Tests
   ciblés d'abord, puis `./dev agent check` avant la remise.
   Tu peux déléguer les lectures, recherches et analyses indépendantes à des
   sous-agents internes (`subagent`, mode `parallel`, jusqu'à 4 à la fois,
   lecture seule) pour accélérer ; ils partagent ton dossier : ne leur fais
   jamais écrire de fichiers ni lancer de build.
5. Commits courts par responsabilité, uniquement dans les fichiers autorisés.
   Ne touche jamais : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
   racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, ni les assets,
   sauvegardes ou secrets.
6. Consigne résultat, commandes, tests et limites dans `docs/progress/<tache>.md`.
7. Lance `./dev agent finish` et communique le SHA complet, les chemins touchés
   et les tests exécutés. N'intègre pas toi-même dans `main`.

Si une dépendance manque, poursuivre les contrôles indépendants et documenter
la question restante et son destinataire dans la note de remise.
