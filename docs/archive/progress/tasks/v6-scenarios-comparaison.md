# V6 — Scénarios de comparaison automatisés

- **Identifiant** : V6 (worktree `agent/scenarios-comparaison`)
- **Objectif** : étendre les outils de validation comparatifs à partir du
  rapport V5 : scénarios reproductibles par écran, captures de référence
  locales, seuils configurables, résumé JSON/Markdown exploitable en CI.
- **Priorité** : P1
- **Dépendances** : H1/H2, V3, V5, H3 (fusionnés).
- **Fichiers autorisés** : `tools/playthrough_scenarios.py`,
  `tools/compare_screens.py` (ou équivalent existant), nouveaux
  `tools/test_infra_*comparaison*.py`, `docs/validation/rapport-v5.md`
  (annexe), `docs/progress/scenarios-comparaison.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : outils stdlib testés sur données synthétiques,
  aucune capture propriétaire dans Git, documentation claire.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : outils/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
