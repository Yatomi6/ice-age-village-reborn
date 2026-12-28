# I2 — Import automatique

Branche `agent/import-automatique`, base `277a8b1229a5632a2299a7661df598aea5d3262f`. Remise locale au coordinateur, sans intégration sur main.

## Résultat

- `crates/reborn-import/src/main.rs` ajoute l’entrée APK et préserve le mode dossier. Python 3 standard lit le ZIP externe et calcule le SHA-256 sans changer les dépendances Cargo. Rust groupe les fragments, appelle les lecteurs existants et publie le cache hors Git. Les points de reprise par groupe permettent de conserver le travail après interruption. Les conversions sont recalculées et les fichiers identiques conservés. Correction de la numérotation des planches dans l’index.
- `crates/reborn-import/tests/import.rs` fabrique des APK synthétiques dans des répertoires temporaires. Couverture du parcours complet, des répétitions et réparations, des entrées absentes ou tronquées, des permissions, du verrou et des chemins interdits.
- [Guide d’utilisation](../../import.md) et présente note dans `docs/progress/import-automatique.md`. Aucune donnée du jeu ajoutée, aucune nouvelle valeur de gameplay.

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-import` a validé les quatre tests d’intégration.
- `./dev agent check` a validé le build, les tests Rust (un ignoré), Clippy et les 30 tests Python d’infrastructure. Avertissements Cargo et Clippy hors du code modifié.
- `bash tools/agent.sh env cargo run --locked --offline -p reborn-import -- --help` a affiché les deux syntaxes.
- `./dev agent conflicts --mine` a indiqué zéro chemin partagé avant remise. Le SHA complet de remise est fourni par `./dev agent finish`.

## Limites et suite

Validation sur échantillons synthétiques uniquement, sans accès au cache partagé. Premier import dans un dossier vide ou absent. Le lecteur AMZ ne valide pas tout le catalogue et les contrôles de contenu des tables et langues sont partiels. La conversion audio est hors périmètre. Prochaine vérification sur un APK personnel de confiance dans un dossier privé distinct, puis comparaison des volumes avec [l’inventaire de référence](../../../research/16-extraction-complete.md) et relance sur la même destination.
