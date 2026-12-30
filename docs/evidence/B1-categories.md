# B1 — Toutes les sections présentes au tutoriel sont visibles

**Détail** : [95-boutique-cartes.md](../../research/95-boutique-cartes.md), [103-boutique-refonte.md](../../research/103-boutique-refonte.md), [92-boutique.md](../../research/92-boutique.md), U037.
**Fichiers à modifier** : `crates/reborn-app/src/loading/market.rs`, `crates/reborn-core/src/shop.rs`.

## Déjà établi (ne pas refaire)

- `FUN_004cff30` construit la liste active `UI+0x10b0` : repère `−1`, puis la
  catégorie `8` (Nouveautés) **seulement si** la liste d'offres
  `UI+0xff0..+0xff8` n'est pas vide, puis `0, 1, 2, 10, 7` (cas 1 à 6 du
  `switch`).
- `FUN_0049437c` (table de saut `016587c0`) associe à chaque catégorie son
  index visuel `UI+0x11f20` et une frame `UI+0x9bc..` :
  `0→3/0x22, 1→4/0x23, 2→0/0x24, 7→1/0x25, 8→2/0x21, 10→5/0x26`.
- Les clés `.LANG` du catalogue, dans l'ordre des indices :
  `_decoration`(0), `_special`(1), `_new`(2), `_animals`(3), `_fun`(4),
  `_social`(5), `_habitat`(6), `_holiday`(7), `_vip`(8). L'indice 3 est
  confirmé par `92-boutique.md`.
- **Ce qui est dessiné aujourd'hui** : uniquement la catégorie courante,
  fiche **173** (`00561270` → `005a1b2c`, visibilité type 7 parent 95,
  centrage `005a1bcc`–`005a1c0c` avec `00542f48`, police `0x520`,
  alignement 3). Ce lecteur **ne donne pas** les catégories inactives.
- Les fiches `84..89` de `19_019` (type 7, `x=30`, `l=188`, `h=55`,
  `y=158,247,336,425,516,603`, parent 95) : **rôle non établi**. Un lot a
  supposé qu'elles portaient les onglets ; le propriétaire a jugé le rendu
  faux et le code a été retiré.

## Ouvert

- Ce que sont réellement `84..89` (qui les remplit, quelle clé).
- Le lecteur des catégories **inactives**, leur ordre, leur état sélectionné
  (frame `w9` écrite en `004944f8`–`00494504`) et le défilement.
- Le code ne doit rien afficher dont la source n'est pas établie : mieux vaut
  retirer qu'inventer.
