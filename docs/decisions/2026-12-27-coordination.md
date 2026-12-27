# Comparaison des tâches actives

Le 27 décembre 2026, les anciennes branches intégrées faisaient remonter des
fichiers hérités de main dans les comparaisons entre agents. Chaque tâche
est désormais évaluée depuis sa base commune avec main. Le calcul conserve
les différences locales, y compris les ajouts à l’index et les nouveaux
fichiers. Les résultats Git sont réutilisés pour la durée de la commande.

La comparaison directe avec main reste indispensable pour détecter les
changements intervenus depuis la création de la branche. Pour examiner
les relations entre branches dérivées les unes des autres, utiliser aussi
`./dev agent conflicts --all`. Ce mode compare chaque paire depuis sa
base commune. Aucune de ces commandes ne prédit les conflits fonctionnels.

Le diagnostic des prérequis et le contrôle de coordination sont indépendants.
La clôture des worktrees reste manuelle pour préserver les sessions ouvertes
et les données locales ignorées par Git.
