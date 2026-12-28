# L1 — Packaging Linux et installation sur nouvelle machine

- **Identifiant** : L1 (worktree `agent/packaging-linux`)
- **Objectif** : rendre le lancement sur une nouvelle machine simple :
  vérifier et compléter `packaging/linux/` (PKGBUILD, `package.sh`,
  `reborn.desktop`, icône), produire un paquet ou une archive lançable, et
  documenter le parcours complet (cloner/télécharger, compiler, importer ses
  assets depuis son APK, lancer). Aucun asset propriétaire.
- **Priorité** : P1
- **Dépendances** : I2 (import automatique) en cours ; ne pas modifier le code
  Rust du moteur.
- **Fichiers autorisés** : `packaging/linux/`, `docs/linux.md` (nouveau),
  `docs/progress/packaging-linux.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/*/src/*`,
  assets/sauvegardes/secrets.
- **Critères de réussite** : scripts reproductibles, doc claire pour une
  nouvelle machine, aucune ressource propriétaire, limites explicitées.
- **Tests** : `./dev agent check` ; test à blanc des scripts si possible.
- **Livrables** : packaging + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
