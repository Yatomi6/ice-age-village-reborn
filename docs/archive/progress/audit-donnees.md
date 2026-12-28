# Q3 — Audit de conformité des données

- **Branche/base** : `agent/audit-donnees` (base `main` initiale du worktree).
- **Périmètre** : `tools/audit_donnees.py`, `tools/test_infra_audit.py`,
  `research/39-audit-donnees.md`, cette note.
- **Résultat** : outil stdlib en lecture seule; inventorie le cache sans lire
  les valeurs des fichiers, compare l’index, le registre de parseurs et les
  tests déclarés. Rapport des lacunes, champs inconnus/confiance moyenne et
  divergences doc/code. Fixtures de tests synthétiques uniquement.
- **Commandes exécutées** :
  - `python3 tools/audit_donnees.py` — OK : 31/31 tables, index cohérent,
    23 API détectées, 8 tables sans parseur identifié.
  - `python3 -m unittest discover -s tools -p 'test_infra*.py'` — OK, 39 tests.
  - `bash tools/agent.sh env ./dev agent check` — OK; suite/build/clippy
    terminés. Le check signale des warnings Rust/Clippy préexistants hors
    périmètre.
- **Limites** : audit statique, ne lance pas les parsers Rust et ne décode pas
  les tables réelles. Les tests de round-trip des sauvegardes capturées exigent
  des données hors cache et restent hors de ce contrôle. Aucun contenu
  propriétaire inclus.
