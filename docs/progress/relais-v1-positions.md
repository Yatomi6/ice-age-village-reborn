# Relais `v1-positions` — départ de Manny et Sid

Lot court sur la position et la direction initiales des deux acteurs visibles.
Sources : [125-v1-positions.md](../../research/125-v1-positions.md).

## Établi

1. **Cases et identités** : acteur 0 = Sid (slot 5, `46_005`), acteur 1 =
   Manny (slot 3, `46_003`). Origines `006cc798` `(10,7)` et `(4,13)`
   (masque `0x801`, rendues telles quelles par `0065d37c`) ; au premier tick
   `0065d4f0` (masque `0x6f0`, surcharge `0x6f4`) les dépose sur `(10,6)`
   (`0x001`) et `(4,6)` (`0x802`).
2. **Monde de `0073c23c`** : `+0xe0/+0xe2 = case`, monde =
   `project(x + 1, y + 1)` car `0073b304` pose l'emprise 1 × 1 et `0073d0ec`
   ne la remplace pas (nom vide → `0073b5fc` = 0). Soit `project(case) +
   (0, 24)`, le coin bas de la case, comme pour les objets fixes.
   Le client posait `project(case)` : 24 px trop haut et premier vecteur de
   pas faussé (le sens du déplacement).
3. **Repère écran** : `0071b508`/`0071b70c` : 1 = haut-gauche, 2 =
   bas-droite, 3 = bas-gauche, 4 = haut-droite (`y+1` est bas-gauche ;
   haut-droite est `x+1, y−1`). Le client employait déjà cette table.
4. **Direction initiale** : `006cc798` pose 3 (Sid) et 2 (Manny), puis
   `0071ed8c` remet `+0x2b8` à 0 avec l'arrêt de la direction précédente :
   anim 6 (flags 0, tête à gauche) pour Sid, anim 5 (flags 1, `flip_x`, tête
   à droite) pour Manny. C'était déjà le cas dans le client.
5. **Sens de marche** : premier `0071bbb4` après 4001 ms, tirages sur 10
   essais, direction rendue perpendiculaire à l'axe testé (table de saut
   vérifiée). Les sens observés par le propriétaire (Manny haut-droite = 4,
   Sid bas-gauche = 3) sont des premiers tirages possibles.
6. **RNG au chargement** : 11 tirages (3 constructeurs, puis 2 × 2 tirages
   par acteur actif sur les deux passages de `006cc798`) ; la durée finale
   `+0x330` est le second tirage du deuxième passage.

## Modifications

- `crates/reborn-app/src/loading/walkers.rs` : `teleport` projette
  `cell + ACTOR_SIZE` ; `load` consomme les 11 tirages (`load_walks`),
  applique `0071b7f4` après la direction initiale, partage `cell_target`
  avec `world_of`.
- Tests ajoutés : `actors_start_on_their_first_free_cells_and_world`,
  `screen_frame_directions_follow_the_projection`,
  `load_consumes_eleven_draws_before_the_first_direction`.
- Sonde temporaire retirée ; `cargo test --locked -p reborn-app walkers` :
  25 réussis.

## Limites

- Aucune vérification visuelle ni capture (le propriétaire juge l'écran).
- Repli `0065d6cc` de `0071bbb4` non reproduit (proposé à `UNKNOWNS`).
