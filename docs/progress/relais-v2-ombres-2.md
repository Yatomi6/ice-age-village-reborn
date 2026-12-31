# Relais · lot `v2-ombres-2` (écart V4 : ombre des oiseaux)

**État : source trouvée, code écrit et testé.**

## Résultat

- `00713b44` (dessin du Critter, ELF `0x613b44 → 0x613e34`) ne fait **qu'un**
  rendu (`0x756964` → `0078bdb4`), sur un seul nœud `[this+0x110]` : aucune
  ombre n'y est dessinée. Idem pour la mise à jour `00713788`.
- La teinte de sprite (`00856608`) n'a que 3 appelants dans tout le binaire
  (fantôme de pose `00714820`, `land_lock` `0073c2bc`, anneau de sélection
  `0073de04`) : l'ombre n'est **pas** une copie noircie d'un sprite.
- Sur les captures de l'original (`~/iav-validation/orig/`) on voit des
  colombes blanches **et** une silhouette grise plate de la même forme, seule, à
  hauteur d'aile : c'est une image à part entière.
- Source : le constructeur `00712dec` a un **cas 1** — même archive `/58`
  entrée 2, animation **4** fixe, alpha `0xff`, couche 7 (contre animation
  aléatoire 0..2 pour le cas 0, l'oiseau). Le gestionnaire `0067672c` choisit le
  type : `1.0 <= random*3.0` → type 0, sinon type 1 (une fois sur trois).
- `crates/reborn-app/src/loading/birds.rs` : `SHADOW_ANIMATION = 4` et, dans
  `Sky::update`, le tirage des lanternes force l'animation 4 quand `3*roll < 1`.
  Test déterministe ajouté (`one_renewal_in_three_is_the_shadow_creature`).

## Commandes

```bash
cargo test --locked -p reborn-app birds      # 4 tests, dont le nouveau : ok
./dev check                                  # voir la réponse du lot
```

## Limites

- Les 25 créatures de départ (`Sky::new`) gardent les animations 0..2 : le
  choix de type n'est décodé que dans le gestionnaire `0067672c`.
- L'option JSON lue en `0067672c` (clé en `.bss`, non lisible) n'est pas
  modélisée : le code suppose l'option active, comme le reste du vol.
- `research/227-v2-ombres-2.md` contient les adresses, le tableau des cas et
  les recadrages des captures.
