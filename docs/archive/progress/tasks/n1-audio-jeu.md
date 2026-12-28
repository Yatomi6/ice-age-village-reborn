# N1 — Audio en jeu : déclenchements, musiques et canaux

- **Identifiant** : N1 (worktree `agent/audio-jeu`)
- **Objectif** : décompiler et documenter le système audio en jeu : musiques
  par écran/état, ambiances, déclenchements de `sfx_*`, canaux, volumes,
  priorités et correspondance avec les banques `.mpc`/WAV existantes.
- **Priorité** : P1
- **Dépendances** : copie privée du projet Ghidra (lecture seule) ;
  `research/13-audio.md` ; `~/iav-cache` en lecture seule.
- **Fichiers autorisés** : `research/13-audio.md`,
  `research/34-audio-jeu.md`, `docs/progress/audio-jeu.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles et tables sourcées (adresse Ghidra +
  table), provenance et confiance indiquées, limites explicites.
- **Tests** : `./dev agent check` (documentation seule).
- **Livrables** : `research/34-audio-jeu.md`, `research/13-audio.md` complété,
  note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
