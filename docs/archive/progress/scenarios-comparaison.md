# V6 — Scénarios de comparaison automatisés

- **Branche** : agent/scenarios-comparaison
- **Base** : 7ad435c (intègre V5/H3, attribution V6)
- **Périmètre** : `tools/playthrough_scenarios.py`, nouveau
  `tools/test_infra_scenarios_comparaison.py`, annexe V6 dans
  `docs/validation/rapport-v5.md`, cette note.

## Résultat

Extension du harnais H2 (`tools/playthrough_scenarios.py`, stdlib uniquement),
sans casser le schéma JSON 1 ni les tests existants :

- `screen` optionnel par scénario, repris dans le JSON et groupé dans le
  Markdown ;
- `profiles` au manifeste (`threshold`, `max_diff_ratio`, `crop`) avec
  `profile` par scénario ou `--profile` par défaut ; résolution valeurs
  internes < `defaults` < profil < scénario ;
- `--markdown <fichier>` : résumé Markdown par écran (statut, mesure, seuils
  effectifs, recadrage, erreur) pour la CI ;
- `--baseline <rapport.json>` : détection de non-régression par aggravation de
  statut (`baseline.regressions`), code 1 si régression, ajouts/retraits
  signalés ;
- `--archive <dossier>` : copie locale du manifeste et des captures avec index
  `archive.json` (SHA-256), refus hors dépôt Git et refus d'écrasement
  divergent, idempotent ;
- protections : sorties (`--report`, `--markdown`, `--archive`) distinctes et
  jamais égales au manifeste ou au baseline.

Aucune capture propriétaire ni asset n'est ajouté ; les tests utilisent des PNG
synthétiques temporaires.

## Commandes exécutées

```bash
python3 -m unittest discover -s tools -p 'test_infra*.py'
bash tools/agent.sh env ./dev agent check
```

## Tests

`tools/test_infra_scenarios_comparaison.py` couvre : résumé Markdown par écran
et échappement, profils et héritage des seuils, baseline (ok, régression,
ajout, retrait, erreurs), archive locale (copie, hashes, idempotence, refus
Git/écrasement), protections de sorties.

## Limites

- L'archive copie des captures locales existantes ; elle ne capture pas
  l'écran.
- Le baseline compare les statuts, pas les métriques détaillées.
- Aucune paire originale/Reborn réelle n'est versionnée ni fournie ; les
  scénarios V5 restent locaux dans `~/iav-validation/`.

## Prochaine action

Rejouer `~/iav-validation/suite.json` avec `--baseline` et `--markdown` après
les corrections R6, puis archiver les captures locales hors Git.
