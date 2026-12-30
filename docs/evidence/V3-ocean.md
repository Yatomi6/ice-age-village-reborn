# V3 — Aucun océan visible au zoom initial

**Détail** : [90-ocean.md](../../research/90-ocean.md), [91-couches.md](../../research/91-couches.md), [91-camera.md](../../research/91-camera.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/village.rs`.

## Déjà établi (ne pas refaire)

- L'eau est une **entrée de carte** : `ld_water` est placé en `(16, −24)` et
  référence le sprite **606**, animation 0 de `58_006` (jointure `start.data`
  + `21_001`).
- `FUN_0066545c` teste quatre noms exacts dont `ld_water` et pose le marqueur
  template `+0x141` ; dans le filtre `0073bc64`, un marqueur non nul mène au
  retour vrai en `0073bd34`, puis le dessin poursuit vers `0073be98`.
- Le zoom de P55 va de 1 à **2,2 en 1000 ms** autour de `(−56,147)`
  (`004c51dc`–`004c51f4`, `006f46c4`, `00869888`, `00869948`, `008699fc`,
  `007367f0`) ; la projection applique le zoom et `UI+0x11e50`
  (`0073beac`–`0073c094`).
- Ordre des couches : la nappe animée de `58_006` passe **avant** les berges
  de `58_000`, elles-mêmes avant les arbres ; aucun nom n'est exclu du dessin
  (`91-couches`).

## Ouvert

Les sources **ne démontrent pas** qu'il faut supprimer ou masquer le sprite :
une modification Rust qui le retire ou le redimensionne n'est pas sourcée.
Ce qui manque : **l'alignement exact à l'écran des bornes projetées du sprite
pendant tout le zoom**, comparé à la position que donne la projection.
C'est un calcul, pas une capture : projette les coins de `ld_water` avec
`zoom`, `UI+0x11e50` et le banc de projection (`007367f0`), et conclus.
