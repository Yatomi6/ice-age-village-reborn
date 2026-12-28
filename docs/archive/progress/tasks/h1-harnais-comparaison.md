# H1 — Harnais de comparaison / playthrough

- **Identifiant** : H1 (worktree `agent/harnais-comparaison`)
- **Objectif** : étendre `tools/compare_captures.py` et le protocole
  `research/20-comparison-harness.md` en harnais de comparaison reproductible
  (captures, scénarios, seuils, rapport JSON) sans dépendance lourde.
- **Priorité** : P1
- **Dépendances** : captures de l'émulateur disponible localement (lecture seule).
- **Fichiers autorisés** : `tools/compare_captures.py`,
  `tools/test_infra_compare.py` (nouveau), `research/20-comparison-harness.md`,
  `docs/progress/harnais-comparaison.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : commandes déterministes, seuils documentés, rapport
  lisible, fonctionnement sans réseau ni dépendance externe.
- **Tests** : tests Python dédiés sur images synthétiques ;
  `python3 -m unittest discover -s tools -p 'test_infra*.py'` ; `./dev agent check`.
- **Livrables** : outil + tests + protocole mis à jour + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
