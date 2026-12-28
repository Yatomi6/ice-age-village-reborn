# P2 — Préparation du portage Android (packaging et import d'assets)

- **Identifiant** : P2 (worktree `agent/android-packaging`)
- **Objectif** : préparer le squelette de distribution Android : vérifier et
  compléter `packaging/android/` (manifeste, build, script), décrire le flux
  d'import des assets depuis l'APK possédé par l'utilisateur, et documenter
  les prérequis (NDK, cible Rust, signature). Aucun asset propriétaire.
- **Priorité** : P2
- **Dépendances** : aucune (ne touche pas au moteur).
- **Fichiers autorisés** : `packaging/android/`, `docs/progress/android-packaging.md`,
  `docs/android.md` (nouveau).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/*/src/*`, assets/sauvegardes/secrets.
- **Critères de réussite** : scripts reproductibles, documentation claire,
  aucune ressource propriétaire, limites matérielles explicitées.
- **Tests** : `./dev agent check` ; test des scripts à blanc si possible.
- **Livrables** : packaging complété + documentation + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
