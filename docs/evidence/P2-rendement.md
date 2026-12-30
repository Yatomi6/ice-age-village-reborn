# P2 — Le rendement de l'habitat est affiché

**Détail** : [88-p6.md](../../research/88-p6.md), [87-selection-compagnon.md](../../research/87-selection-compagnon.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/companion.rs` (calcul dans `crates/reborn-core/src/breeding.rs`).

## Point de départ

Le calcul du rendement, son **unité** et sa **clé `.LANG`** ne sont pas
décodés. À faire dans cet ordre :

1. Trouver la source du nombre (champ du modèle d'animal, de l'habitat, ou
   calcul) à partir des appels de P6 listés dans `88-p6.md`.
2. Établir l'unité réellement employée (quantité par heure / par cycle).
3. Trouver la clé de libellé ; **aucun repli anglais ni texte inventé** si elle
   manque (U017).

Modèle et frame de la vignette : voir [P1](P1-vignette.md).
