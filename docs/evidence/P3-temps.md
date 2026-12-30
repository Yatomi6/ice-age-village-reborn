# P3 — Le temps de production est affiché

**Détail** : [88-p6.md](../../research/88-p6.md), [95-boutique-cartes.md](../../research/95-boutique-cartes.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/companion.rs`.

## Point de départ

- Origine du temps et **unité** (secondes, millisecondes, minutes) : à établir.
- Format localisé : réutiliser ce que fait déjà `coin_price.rs` pour les
  durées, sans dupliquer un format inventé.
- **Fréquence de mise à jour** : un temps figé au moment de l'ouverture n'est
  pas conforme. Établir comment l'original rafraîchit P6, et tester les deux
  états (compagnon sélectionné, puis autre sélection).

Repère utile : `0050bf6c` cases `0x32/0x33` peut appeler le callback de tuto
avec `0x13` et `006f6aac` sous un garde sur `UP13SidDiving_T0` (U030).
