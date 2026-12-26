# H2 — Scénarios de validation 1:1 et non-régression

- **Identifiant** : H2 (worktree `agent/validation-1to1`)
- **Objectif** : transformer le harnais H1 en validation reproductible :
  scénarios de comparaison (jeux d'images de référence + captures locales),
  seuils par scénario, rapport JSON global, code de sortie CI, et protocole
  documenté pour comparer Reborn à l'original.
- **Priorité** : P1
- **Dépendances** : H1 (fusionné) ; captures locales en lecture seule.
- **Fichiers autorisés** : `tools/compare_captures.py`, `tools/playthrough_scenarios.py`
  (nouveau), `tools/test_infra_compare.py`, `research/20-comparison-harness.md`,
  `research/35-validation-1to1.md`, `docs/progress/validation-1to1.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : commandes déterministes, stdlib uniquement, tests
  sur images synthétiques, rapport lisible, aucune dépendance réseau.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : outils + tests + docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
