# H3 — Validation automatique en CI

## Résultat

- Le workflow Linux lance explicitement les scénarios comparatifs H2/V3 sur
  des PNG synthétiques via `test_infra_compare.py`; aucun asset local n'est
  nécessaire.
- L'audit de cache `audit_donnees.py` est exécuté si `~/iav-cache` existe.
  Sinon, le job émet un avis de skip explicite; les tests synthétiques de
  `test_infra_audit.py` restent exécutés dans `./dev check`.
- `./dev check` conserve les contrôles de sécurité des fichiers suivis, liens,
  formatage des modules techniques, build/tests Rust du workspace, Clippy et
  tous les tests Python `test_infra*.py`, dont les parseurs de formats.

## Commandes et tests

- `python3 -m unittest discover -s tools -p 'test_infra_compare.py' -v` — réussi,
  13 tests.
- `python3 tools/audit_donnees.py --cache "$HOME/iav-cache" --repo-root .` —
  réussi en lecture seule; index conforme. Le rapport statique indique des
  parseurs déclarés pour 23/31 tables et aucun round-trip table démontré.
- `bash tools/check.sh` — réussi.
- `./dev agent check` — réussi.
- Branche sans cache simulée avec `HOME=/nonexistent` — le workflow émet le
  message de skip attendu.

## Limites

- L'audit du cache réel est intentionnellement omis quand aucune donnée locale
  n'est disponible; les tests synthétiques valident alors le comportement de
  l'auditeur sans recopier de données propriétaires.
- Les contrôles de formats s'appuient sur les tests Rust existants du workspace
  et non sur un audit de tables extraites réelles.
