# C2 — Sons d'achat et couverture audio UI

## Résultat

- Les sons `sfx_shop_object_buy` et `sfx_shop_object_locked` ne sont pas
  récupérables depuis les ressources fournies localement.
- Vérifié dans le pack APK lisible constitué de
  `~/apks/iav_assets/assets/20000..20003` et dans le soundpack des six splits
  AMZ déjà extraits depuis `assets/iav_data.amz` sous `~/iav-cache/amz` :
  aucun des deux labels XML et aucun fichier d'archive correspondant n'y figure.
- Aucun fichier WAV correspondant ni entrée `sfx_shop*` n'existe dans
  `~/iav-cache/audio` / `manifest.tsv`. Aucun asset propriétaire n'a été copié
  dans le dépôt ou le cache.
- Ajout d'un test Python qui vérifie que ces deux entrées restent identifiées
  comme trous de couverture lorsqu'elles sont déclarées par un soundpack mais
  absentes du manifeste/WAV.

## Périmètre et limites

- La demande utilisateur spécifiait C2, mais `docs/prompts/c2-audio-achats.md`
  et `docs/progress/tasks/c2-audio-achats.md` sont absents de cette branche.
- L'absence est vérifiée dans le pack audio APK, les splits AMZ locaux et le
  cache audio. Pas de remplacement inventé ni de récupération externe.

## Tests

- `bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra*.py'`
  : 53 tests, OK.
- `bash tools/agent.sh env ./dev agent check` : OK, avec les avertissements
  Clippy déjà présents sur le code Rust et `workspace.package.authors`.
