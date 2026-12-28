# H4 — CI des profils et scénarios V6

## Résultat

Le workflow Linux lance les comparaisons V6 via `tools/infra/ci_comparaison.py`.
Le manifeste local par défaut est `~/iav-validation/suite.json` et peut être
remplacé par `IAV_VALIDATION_MANIFEST`. Chaque profil déclaré est exécuté ;
les rapports JSON et Markdown ainsi qu'un résumé de tendance sont publiés dans
`dist/comparaison/` et le résumé Markdown est ajouté à `$GITHUB_STEP_SUMMARY`.
Un baseline local facultatif (`IAV_VALIDATION_BASELINE`) affiche les régressions,
ajouts et retraits par profil. Sans manifeste local, l'étape écrit un rapport
`skipped` et la CI reste verte.

Le manifeste, le baseline et toutes les captures sont exigés hors du dépôt.
Seuls les rapports sans données d'image sont téléversés comme artefacts ;
aucune capture ni différence PNG n'est créée ou versionnée.

## Commandes et tests

- `python3 -m unittest discover -s tools/infra -p 'test_infra*.py' -v`
- `bash tools/check.sh`
- `./dev agent check`

Les tests utilisent des PNG synthétiques temporaires pour couvrir le skip,
l'exécution des profils, la tendance baseline et le rejet de chemins de capture
dans le dépôt.

## Limites

- Les comparaisons réelles sont ignorées sur les runners sans manifeste et
  captures locales ; ces données ne sont pas transférées dans GitHub Actions.
- Sans `IAV_VALIDATION_BASELINE`, le résumé indique que la tendance historique
  n'est pas calculable.
