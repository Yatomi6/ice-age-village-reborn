# B2 — Le catalogue affiche tous les animaux attendus

**Détail** : [95-boutique-cartes.md](../../research/95-boutique-cartes.md), U031.
**Fichier à modifier** : `crates/reborn-app/src/loading/market.rs`.

## Déjà établi

- `FUN_005f1edc` construit la page courante : **12 emplacements**
  `UI+0x1008[0..12]` remplis depuis la liste `UI+0xff0..+0xff8`, avec
  `UI+0x1150` = curseur, décalage `−3` (ou `−2` pour la catégorie 12) et saut
  d'un emplacement quand `00608c08(modèle, offre)` est vrai.
- `FUN_006aea64` est le filtre/tri : visibilité `+0x6b`, niveau
  (`*(short*)(carte+100)` comparé à `*(int*)(*(global+0x4c0)+0x280)`), liste de
  clés `+0x67`, prix `+0x34`/`+0x48` par `006ae924`/`006ae9c4`, réordonnancement
  selon la liste `+0x78`.
- La branche `006afecc` citée par `83-p19.md` **n'est pas une fonction**
  (aucun début de fonction Ghidra à cette adresse).

## Le verrou, désormais levé

`FUN_005faf64` (dessin des fiches, 29 132 octets) échouait à la décompilation.
Ce n'était **pas** un délai : le plafond de charge utile du décompilateur
(8 Mo). `tools/ghidra/DecompAt.java` et `DecompBatch.java` règlent maintenant
`setMaxPayloadMBytes(512)`. **Relance la décompilation de `005faf64`** : c'est
par elle que B2, B5 et B6 se débloquent.
