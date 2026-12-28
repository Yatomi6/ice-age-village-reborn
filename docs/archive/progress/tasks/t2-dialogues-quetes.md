# T2 — Dialogues et textes de quêtes (clés `.LANG`)

- **Identifiant** : T2 (worktree `agent/dialogues-quetes`)
- **Objectif** : extraire et valider les dialogues/textes de quêtes à partir des
  tables et des 16 langues `.LANG` : clés manquantes, traductions, modèles de
  messages, cohérence des références, avec un outil reproductible et des tests.
- **Priorité** : P1
- **Dépendances** : `~/iav-cache` en lecture seule (tables, lang).
- **Fichiers autorisés** : `tools/quest_dialogues.py` (nouveau),
  `tools/test_infra_dialogues.py` (nouveau), `research/38-dialogues-quetes.md`,
  `docs/progress/dialogues-quetes.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : script stdlib reproductible, rapport de couverture
  par langue, tests sur données synthétiques, aucun texte propriétaire commité.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : outil + tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
