# Relais — lot `niveau-montee-etoiles` (30 décembre 2026)

## Établi (aucune valeur inventée, aucun plein écran)

- `FUN_00721d20` et `FUN_0073de04` lues **en entier** (50 et 63 lignes).
- L'étoile bleue d'XP n'est **pas une animation** : c'est un **sparkle de 8 quads**
  texturés (4 diagonales + 4 cardinales) autour de
  `(int[obj+0x264], int[obj+0x268])`, décalage et **taille de quad identiques**
  `f = 2 × DAT_019ac320 × f32[UI+0x11e50]`.
- `f32[UI+0x11e50] = 1,0` (deux écrivains, tous deux `0x3f800000`).
- Le seuil `0x23` de `FUN_00721d20` est un **seuil de distance en pixels** entre deux
  mesures de position, **pas** un renvoi de fiche `19_011` ni d'anim `36_004` : la
  piste « fiche porteuse » tombe.
- La texture du quad vient du **global `*(DAT_019ac2d8+0xb60)`**, pas de `obj+0x110`.

## Ce qui reste ouvert (UNKNOWNS chiffré)

1. Valeur de `DAT_019ac320` à l'ouverture de `0xb` (8 écrivains, ligne 283149 :
   `(iVar6/iVar5) * DAT_019ac340`). `f = 2 × DAT_019ac320` ; les boîtes mesurées
   (80 × 108, 58 × 94) imposent `f ≈ 27` et `f ≈ 19` px.
2. Fichier source de la texture `UI+0xb60` (ligne 227938 du dump).
3. Appelant de `FUN_00721d20` (méthode virtuelle, slot `+200`).

**Aucun code de dessin ajouté** : tant que `f` et la texture ne sont pas sourcés, on
n'écrit rien (règle d'or). La géométrie du panneau, le fond bleu, les cartes, le titre
et le bouton n'ont **pas** été touchés.

Détail : `research/228-niveau-montee-etoiles.md`.
