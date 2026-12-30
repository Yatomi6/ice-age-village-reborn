# P1 — Le panneau de recherche affiche la vignette de l'animal

**Détail** : [88-p6.md](../../research/88-p6.md), [87-selection-compagnon.md](../../research/87-selection-compagnon.md), [95-boutique-cartes.md](../../research/95-boutique-cartes.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/companion.rs`.

## Déjà établi

- P6 est ouvert par le clic sur l'habitat ; la sélection écrit `UI+0x1140`
  (`3` à l'appui, `−1` à l'initiative de `004db9fc`).
- `004951e8` lit le mot modèle `+30` ; `0049535c`/`004953fc` prennent l'entrée
  0 de la table relative `01658824` sur le profil accepté par le tutoriel.
- Le renvoi vers la boutique (`004951e8 → 0062c6fc`) trouve `ani_sloth` dans
  la liste d'offres `UI+0xff0..+0xff8`.

## Ouvert

Le **modèle et la frame de la vignette** dans le contexte de la sélection.
Piste : `004c0630`, `004c077c`, `004c080c` (chaîne de P6 dans `88-p6.md`) et
le champ modèle déjà lu par `004951e8`.
