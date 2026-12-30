# B4 — Le fond derrière la boutique diffère du village seul

**Détail** : [91-couches.md](../../research/91-couches.md), [92-boutique.md](../../research/92-boutique.md), [90-ocean.md](../../research/90-ocean.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/village.rs` (pas `market.rs`).

## Déjà établi

- L'ordre de dessin du village est décodé : `004bc134` → `0049814c` ;
  `00498898` → `00497fc8` → `004980d8` appelle `0052fd10` sur la liste 0 ;
  en dessin direct `0052adb0` puis `0052bde0` appellent `00551f60`, et la
  deuxième boucle appelle `+60` puis suit `+100`.
- Le tri est fixé par `0073d140`–`0073d15c` (demi-dimensions) ; la priorité
  vient de `0073b304` (`+284` initialisé à 3 par `0073b36c`), `00721160`
  (chemins), `00713e80` (sous-types 2 et 3, ou `+144 = 2`) et `00713ee8`
  (sous-type 5).

## Ouvert

Aucune note ne décrit les **passes de dessin autour de P19** ni la couche
exacte qui diffère quand la boutique est ouverte. À établir : la suite d'appels
entre l'ouverture de P19 et le premier dessin du village, et l'identifiant de
la couche en trop ou manquante.

Piste : `004cff30` (boutique) est appelé par `00494228` et `0051ad10` —
remonter ces deux appelants et regarder ce qu'ils dessinent avant/après.
