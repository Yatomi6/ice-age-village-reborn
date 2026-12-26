# I1 — Interface 1:1 (écrans, positions, transitions)

- **Identifiant** : I1 (worktree `agent/interface-1to1`)
- **Objectif** : décrire les écrans originaux (menu, village, boutique, quêtes,
  nurserie, collections), leurs positions/tailles, transitions et sons
  déclencheurs, à partir de `libiceage.so`, des tables et des `.LANG`.
- **Priorité** : P1
- **Dépendances** : copie privée du projet Ghidra (lecture seule) ;
  `~/iav-cache` en lecture seule.
- **Fichiers autorisés** : `research/30-interface-1to1.md`,
  `research/09-fonts.md` (complément), `docs/progress/interface-1to1.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : écrans et transitions sourcés (adresse Ghidra,
  tables, clés `.LANG`), provenance et confiance indiquées, limites explicites.
- **Tests** : `./dev agent check` (documentation seule).
- **Livrables** : `research/30-interface-1to1.md`, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
