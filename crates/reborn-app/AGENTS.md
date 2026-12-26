# Client
- Réserver main.rs aux branchements coordonnés. Isoler les fonctionnalités dans des modules et garder la simulation dans le cœur.
- Utiliser un profil temporaire pour les tests d’écriture. Tester la reprise après interruption pour toute modification de transaction.
- Lancer `cargo test --locked -p reborn-app`, puis `./dev build` et `./dev smoke` pour le rendu. Indiquer le mode et la résolution de tout benchmark.
