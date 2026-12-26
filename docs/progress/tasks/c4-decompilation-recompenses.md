# C4 — Barèmes de récompense mini-jeux, Dino World et loterie (PC-20)

- **Identifiant** : C4 (worktree `agent/decompilation-recompenses`)
- **Objectif** : décoder — ou documenter comme non disponible côté client — les
  barèmes `RewardScale` (`crates/reborn-core/src/minigames.rs`), les tables
  `21_018`/`21_020` et la loterie/chasse au trésor, via Ghidra
  (`libiceage.so`, projet `/tmp/ghidra_proj`, base d'image `0x100000`,
  scripts `tools/ghidra/`). `research/28-mini-jeux-dino.md` soupçonne des
  valeurs côté serveur : le confirmer ou les décoder.
  Chaque valeur retenue porte sa provenance (table/fonction/adresse) et son
  niveau de confiance. Ne jamais inventer de récompense.
- **Priorité** : P2
- **Dépendances** : M1, W1, V12 (fusionnés) ; **accès Ghidra exclusif** (seul
  agent autorisé à ouvrir le projet Ghidra à la fois).
- **Fichiers autorisés** : `research/28-mini-jeux-dino.md`,
  `research/54-recompenses-minijeux.md`, `crates/reborn-formats/src/**` et
  tests associés, `docs/progress/decompilation-recompenses.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, `crates/reborn-app/**`,
  assets versionnés, sauvegardes, secrets.
- **Critères de réussite** : valeurs décodées avec provenance ou impossibilité
  démontrée et documentée ; parseurs/tests ajoutés si des tables sont décodées.
- **Tests** : tests ciblés `cargo test -p reborn-formats --locked` puis
  `./dev agent check`.
- **Livrables** : note(s) `research/` + code/tests éventuels + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
