# B5 — Un point d'exclamation surmonte le bouton d'information

**Détail** : [95-boutique-cartes.md](../../research/95-boutique-cartes.md), [90-prix.md](../../research/90-prix.md), U033.
**Fichier à modifier** : `crates/reborn-app/src/loading/market.rs`.

## Déjà établi

- Le bouton d'information est le **36** (`28_000`, frames **76/77**), sa zone
  d'appui passe par `004db4c0` ; le chemin d'appui est
  `00646124 → 004db41c → 004db4c0`, le relâchement `004db824`.
- Le prix et l'icône d'information sont déjà rendus en diagnostic
  (`90-prix.md`).

## Ouvert

La **condition** et l'**ancrage** du marqueur ne sont pas trouvés : ils sont
dans `FUN_005faf64` (voir [B2](B2-catalogue.md) — le verrou de décompilation
est levé). Sans condition sourcée, ne dessine rien.
