# R7 — Chargement et rendu des textures originales dans le client

- **Identifiant** : R7 (worktree `agent/textures-originales`)
- **Objectif** : rendre le client 1:1 visuellement en chargeant et en
  affichant les textures originales du cache local (atlas PNG + métadonnées,
  textures UI, fonds, logo/titre, sol de village, icônes, boutons, HUD) à la
  place des formes vectorielles de remplacement, avec conversion correcte de
  la clé magenta et repli propre si le cache est absent.
- **Priorité** : P0
- **Dépendances** : R6 (pour éviter les conflits `main.rs`), V5 (rapport
  d'écarts), extraction/I2 (cache local).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/Cargo.toml` (si nécessaire), modules d'aide dans
  `crates/reborn-app/src/` (nouveaux), `docs/progress/textures-originales.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : les écrans principaux affichent les vraies
  textures du cache (fonds, logo, HUD, sol, icônes), les glyphes ne sont plus
  magenta, comparaison V5/H2 en amélioration nette, aucun asset dans Git, aucun
  crash sans cache.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
