# Q3 — Audit de conformité des données décodées

- **Identifiant** : Q3 (worktree `agent/audit-donnees`)
- **Objectif** : produire un audit reproductible de conformité des données :
  vérifier que les tables du cache local, les parseurs et les round-trips
  couvrent les fichiers réels, lister les champs inconnus, les valeurs à
  confiance moyenne et les écarts entre documentation et code.
- **Priorité** : P1
- **Dépendances** : cache local `~/iav-cache` en lecture seule ;
  `crates/reborn-formats`, `research/` (fusionnés).
- **Fichiers autorisés** : `tools/audit_donnees.py` (nouveau),
  `tools/test_infra_audit.py` (nouveau), `research/39-audit-donnees.md`,
  `docs/progress/audit-donnees.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : script stdlib reproductible, rapport clair,
  tests sur données synthétiques, aucune donnée propriétaire commitée.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : outil + tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
