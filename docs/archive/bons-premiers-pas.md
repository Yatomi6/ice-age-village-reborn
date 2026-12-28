# Bons premiers pas

Bienvenue ! Ce guide propose quelques contributions de petite taille pour
découvrir le dépôt. Vous pouvez aussi consulter le [guide de contribution](../../CONTRIBUTING.md)
et le [tableau des tâches](progress/board.md).

## Avant de choisir

1. Vérifiez dans le tableau qu'un travail semblable n'est pas déjà attribué.
2. Pour un changement conséquent, ouvrez d'abord une issue afin de convenir du
   périmètre et des critères d'acceptation.
3. Lisez les consignes `AGENTS.md` du dépôt et, pour du code, celles de la crate
   concernée.
4. Les tests doivent fonctionner sans cache d'assets. N'ajoutez jamais au dépôt
   d'APK, d'asset original, de table extraite, de sauvegarde ou de secret.

## Idées de petites contributions

- **Améliorer une documentation** : clarifiez une étape dans `docs/`, vérifiez
  les commandes et les liens à partir du dépôt, puis lancez `./dev check`.
- **Ajouter un test de format autonome** : dans `crates/reborn-formats`, ajoutez
  un cas limite avec des octets synthétiques (par exemple une entrée tronquée),
  en suivant les tests existants. Aucun fichier extrait du jeu n'est nécessaire.
- **Améliorer un message d'erreur ou une aide CLI** : choisissez une commande
  existante, confirmez son comportement dans le code et couvrez le changement
  avec un test ciblé si possible.

Ces idées sont des pistes, pas des tâches déjà ouvertes. Vérifiez le tableau et
demandez confirmation dans une issue avant de commencer un changement qui touche
plusieurs composants.

## Vérifier et transmettre

Dans votre worktree, lancez `bash tools/agent.sh env ./dev agent check` avant de
transmettre le travail. Décrivez les changements et les vérifications dans la
pull request, en signalant clairement toute limite ou vérification non exécutée.
