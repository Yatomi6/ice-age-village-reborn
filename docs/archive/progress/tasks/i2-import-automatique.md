# I2 — Import automatique des assets (APK → cache local)

- **Identifiant** : I2 (worktree `agent/import-automatique`)
- **Objectif** : rendre l'import des assets depuis un APK possédé par
  l'utilisateur simple et reproductible : une commande qui décompresse l'APK,
  extrait les archives AuroraX et `iav_data.amz`, déchiffre les tables,
  produit le cache local (`~/iav-cache`) avec progression, vérifications et
  reprise, sans jamais copier d'asset dans le dépôt.
- **Priorité** : P1
- **Dépendances** : `crates/reborn-import`, `crates/reborn-formats` (fusionnés).
- **Fichiers autorisés** : `crates/reborn-import/src/main.rs`,
  `crates/reborn-import/tests/` (nouveau), `docs/import.md` (nouveau),
  `docs/progress/import-automatique.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : import complet depuis un APK de test ou un
  échantillon local, sortie claire, tests synthétiques, aucune dépendance
  réseau, aucune donnée propriétaire dans Git.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-import` ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
