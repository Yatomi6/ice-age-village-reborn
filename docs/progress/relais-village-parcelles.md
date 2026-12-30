# Village — parcelles, tranche 1 ouverte

[Recherche 122](../../research/122-village-parcelles.md) · 30 décembre 2026

Le dessin direct résout chaque frame depuis amz/tile.data. Avec le cache
local, le format 11 × 11 déclenche la remise à zéro ARM64. La neige reste
uniforme. Aucun contraste ajouté sans source.

À reporter par l'intégrateur dans [U003](../../UNKNOWNS.md), fichier partagé
réservé. Identifier la couche qui distingue les deux parcelles ouvertes du
reste et vérifier si les verrous diffèrent visuellement du terrain sans
objet. Suivre le lecteur +110 dans 0073be30 et l'origine du modèle renvoyé
par 0073b5fc. La branche +e4 à 0073c10c renseigne l'interface.

- `cargo test --locked -p reborn-app ground_` réussit (3 tests). Deux
  indices différents donnent des frames distinctes sur grille synthétique.
  Le test clair/sombre reste bloqué faute de correspondance avec ces états.
- `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  lancé avec limite de 30 s. Compilation réussie, aucune capture ni
  validation visuelle. Essai propriétaire en attente.
