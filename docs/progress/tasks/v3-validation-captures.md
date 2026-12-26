# V3 — Campagne de captures et comparaison 1:1 du client

- **Identifiant** : V3 (worktree `agent/validation-captures`)
- **Objectif** : mettre en œuvre le protocole H2 sur le client réel : lancer
  `reborn-app`, capturer les écrans clés (village, boutique, quêtes, nurserie,
  collections, mini-jeux), comparer avec les captures de référence quand elles
  existent, et consigner écarts, seuils et actions correctives.
- **Priorité** : P1
- **Dépendances** : H2, D2, Q2 (fusionnés) ; captures locales en lecture seule.
- **Fichiers autorisés** : `tools/compare_captures.py`,
  `tools/playthrough_scenarios.py`, `research/36-campagne-captures.md`,
  `docs/progress/validation-captures.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : rapport reproductible, captures hors Git, écarts
  documentés avec priorité, aucune régression des tests.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : rapport, doc, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
