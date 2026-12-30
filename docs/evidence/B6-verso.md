# B6 — Le bouton d'information retourne la carte

**Détail** : [95-boutique-cartes.md](../../research/95-boutique-cartes.md), [89-carte.md](../../research/89-carte.md), U033.
**Fichier à modifier** : `crates/reborn-app/src/loading/market.rs`.

## Déjà établi

- Chemin d'appui : `00646124 → 004db41c → 004db4c0`, relâchement `004db824`.
- La bascule de face est `+fa8 → +fc0` par `005faecc`.
- Le client sait déjà dessiner la face avant (illustration, titre, prix) :
  `43df722`, `2cd2b5e`, `89-carte.md`.

## Ouvert

Le **verso** : champs, textes et mise en page des statistiques ne sont pas
décodés (`005faf64`, débloqué — voir [B2](B2-catalogue.md)). Tester **plusieurs
cartes** et le retour, **sans déclencher d'achat**.
