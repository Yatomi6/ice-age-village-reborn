# Relais — chargement-images-4

## Résultat

- L'importateur sépare les fichiers : `gameloft_logo.png` vers
  `splash/gameloft_logo.png`, l'image downloader vers `splash/logo.png`.
- Le client affiche la phase Gameloft sur le dégradé APK avec le `CENTER_CROP`
  historique, puis toute l'image studios centrée sur blanc, puis le chargement
  et P55.
- Chaque phase initiale a un minimum déterministe de 1 000 ms. Cette durée est
  un choix Linux pour la lisibilité, pas une valeur native établie; la barre
  atteint 100 % après 200 ms et reste affichée jusqu'au minimum.
- La preuve AXML contredit une prémisse du prompt :
  `gi_layout_logo.xml` référence `data_downloader_spash_logo` avec
  `scaleType=6`. Le code suit la séparation observée et demandée par le
  propriétaire, mais cette association ne peut pas être décrite comme celle du
  layout natif. Détail et limites :
  [recherche 168](../../research/168-chargement-images-4.md).

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-app` : 120 tests
  réussis.
- `bash tools/agent.sh env cargo test --locked -p reborn-import` : 8 tests
  unitaires et 5 d'intégration réussis.
- `bash tools/agent.sh env cargo run --locked -p reborn-import -- --splash
  ~/apks/iav-orig-resign.apk /var/tmp/reborn-p55.qVWSpREh` : réussi.
- Les deux logos et neuf ressources de chargement extraits dans le cache privé
  sont identiques octet pour octet aux entrées correspondantes de l'APK.
- `rustfmt --edition 2021 --config skip_children=true --check` passe sur les
  deux fichiers Rust du client modifiés.
- `./dev check` : code de sortie 0; build et Clippy réussis, 367 tests Rust
  réussis (2 ignorés) et 85 tests Python, `OK`.
- Pas de capture, comparaison visuelle ni essai propriétaire dans ce lot.
- Les avertissements Rust/Clippy existants restent non bloquants.

## Inconnues à transmettre à l'intégrateur

- Étendre U014 sur le lien entre le PNG `gameloft_logo` et l'écran Gameloft; le
  layout `gi_layout_logo.xml` pointe actuellement sur le PNG downloader.
- Compléter U026 en séparant la fermeture native du logo (sans durée fixe) du
  minimum Linux de 1 000 ms par phase (choix de lisibilité, durée native
  inconnue).
- Maintenir U028 ouvert : l'ordre visuel Gameloft → studios → chargement → P55
  est observé par le propriétaire, pas établi par le chemin natif.