# B3 — Les soldes réels figurent dans la barre supérieure

**Détail** : [95-boutique-cartes.md](../../research/95-boutique-cartes.md), U032, [82-file-habitat-animal.md](../../research/82-file-habitat-animal.md).
**Fichiers à modifier** : `crates/reborn-app/src/loading/market.rs`, `coin_price.rs`.

## Déjà établi

- La barre est la fiche **134** (`24_004`, frame **444**) et les fiches
  `135..137`.
- `UI+848 = 50` ; `004db9fc` initialise `UI+0x1140` à `−1` et l'appui y écrit
  `3`.
- Le **portefeuille du profil neuf** est initialisé par `0080834c` : `5000`
  et `20` (cases 0 et 1). `00808484` borne le solde à `0x7ff89ec0`.
- Le format d'affichage passe par `00730534`.

## Ouvert

Les **lecteurs de texte des montants** ne sont pas identifiés. C'est la
première chose à faire : chercher qui écrit le tampon affiché par les fiches
`134..137` et remonter aux cases 0/1 du portefeuille.
Ne déclenche **aucun achat** : la dépense se teste en test unitaire.
Vérifie la variante du binaire : une version modifiée change les ressources à
la dépense.
