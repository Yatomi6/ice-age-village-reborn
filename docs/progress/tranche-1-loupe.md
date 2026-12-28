# Tranche 1 — détecter les contours roses

Le test Linux utilise le chargeur et le dessin de `loading.rs` sur un fond
noir de mêmes dimensions, dans un répertoire temporaire. Le cache reste en
lecture seule. Aucune capture n'est écrite. Le test suppose un texte blanc
sur noir et échoue si tout est noir ou si un pixel a R > V et B > V.
Il faudra revoir ce critère si le panneau reçoit des éléments colorés.

Depuis la version à contrôler, avec un affichage graphique disponible, lancer

```bash
cargo run --locked -p reborn-app --example check_loading_font -- ~/iav-cache
cargo test --locked -p reborn-app --example check_loading_font
```

Vérifié en 1280 × 720 sous Xvfb avec rendu logiciel. Le contrôle détecte la
régression de `365d65c`. En chargeant à la compilation le module de travail
de main qui convertit la clé magenta avant l'envoi au GPU, il passe.
La conversion est documentée dans [la recherche 45](../../research/$(basename "$(ls research/45* | head -1)")) au §4.1.
Le correctif de l'autre agent reste dans son répertoire de travail.
Le test ne valide ni le choix de police ni la position du texte.
La recette visuelle reste à faire avec `./dev run ~/iav-cache`.
