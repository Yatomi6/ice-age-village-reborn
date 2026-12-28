# D6 — Templates GitHub et bons premiers pas

## Résultat

- Ajout de formulaires GitHub en français pour signaler un bug, proposer une
  tâche ou partager une idée, ainsi que d'un modèle de pull request.
- Ajout de `CITATION.cff` avec le nom du projet, les contributeurs, la version
  `0.2.0`, la licence MIT et l'URL du dépôt, d'après les métadonnées du workspace.
- Ajout d'un guide avec trois pistes autonomes et des consignes pour vérifier
  les tâches déjà attribuées et ne pas ajouter de données propriétaires.

## Vérifications exécutées

- `bash tools/agent.sh env ./dev agent check` — terminé avec le code 0 ; la
  compilation, les vérifications du dépôt et 52 tests Python ont réussi.
- Analyse YAML par Ruby (`YAML.safe_load_file`) des trois formulaires et de
  `CITATION.cff` — valide.
- Vérification des liens relatifs du guide — valide ; URL du tableau des tâches
  et du guide de contribution vérifiées avec `curl` — HTTP 200.
- `git diff --check` — valide.

## Limites

- Le validateur de schéma CFF et le rendu réel des formulaires dans l'interface
  GitHub n'ont pas été exécutés ; les fichiers ont été vérifiés comme YAML.
- Clippy a affiché des avertissements préexistants dans `Cargo.toml` et
  `crates/reborn-app/src/main.rs`, fichiers hors périmètre ; la commande a
  néanmoins réussi.
- Les exemples du guide sont des idées, pas des tâches déclarées disponibles ;
  vérifier le tableau avant de commencer.
