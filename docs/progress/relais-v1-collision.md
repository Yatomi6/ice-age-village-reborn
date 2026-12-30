# Relais `v1-collision` — V1, les occupants ne traversent plus les éléments

**Résultat : le code de collision était fidèle au binaire ; la cause visible
était le tri de dessin (`0073b768`), jamais appliqué après un pas.** Le
marcheur gardait la clé de sa case de chargement et passait donc *devant*
les arbres, le rocher et l'habitat au lieu de passer derrière.

Sources : [113-v1-collision.md](../../research/113-v1-collision.md).

## Les trois questions, tranchées par le binaire

1. **Bit `0x800` de `0071f2d8`** : c'est bien un bit « franchissable »
   (`tbnz w0,#0xb`, puis `tst w0,#0x400`). Décompilation et assembleur de
   `0x71f2d8`–`0x71f360` sur copie jetable
   (`/home/yatomi/tmp/ghidra_proj_v1coll`, `-noanalysis`). `passable()` est
   conservé tel quel.
2. **Masque de `(2, 2)`** : `00665054(2, 2) = 0x5e`, `0073b570(0x5e) = 0x802`.
   Table `01665c40` relue : `0x46, 0x44, 2, 6, 0x46, 0x46, 0x46, 0x200`.
   Sur le cache du propriétaire, les seuls `(2, 2)` sont les 11 `env_road`
   1 × 1 : `0x802` est le masque des **routes**, franchissables par
   `0071f2d8`. Un habitat `ani_*` est `(0, 0)` → `0x46`, non franchissable.
   `0x46` pour `(2, 2)` fermerait les routes : refusé.
3. **Ce que consultent `0071b508` et `0071bbb4`** : la cellule seule (slot
   `+0xf8`, `0071f2d8`), plus `0071b70c` dans le test d'arrivée et le repli
   `0065d6cc` (masque `0x6f0`) du choix de direction. Rien d'autre.

## Ce qui a été fait

- `crates/reborn-app/src/loading/walkers.rs` : commentaires sourcés de
  `passable()` et `collision()` ; tests
  `a_habitat_blocks_the_step_and_a_road_does_not` et
  `a_habitat_on_the_way_stops_the_step` (un habitat bloque le pas, une case
  libre reste franchissable, une route reste franchissable).
- `crates/reborn-app/src/loading/village.rs` : `Placement` porte la clé
  `+0x274` ; `draw_order` (0073b768) trie les placements à chaque image par
  la clé courante — celle du `Walker` pour un marcheur — au lieu de l'ordre
  du chargement. Test `the_drawn_order_follows_the_walker_key`.

## Contrôles

- `cargo test --locked -p reborn-app` : 46 tests, 0 échec.
- Simulation de la grille du cache (`/var/tmp/reborn-p55.qVWSpREh`, sonde
  temporaire retirée) : 15 000 images, **aucune** image sur une case non
  franchissable ; cases visitées uniquement `0x001` (parcelle) et `0x802`
  (route). La collision était donc bien appliquée.
- Aucune capture (consigne) : le propriétaire juge l'écran.

## Ce qui reste ouvert

- L'**aperçu d'habitat** du panneau (`004d5a1c`, `0x4d68c0`) n'occupe pas la
  grille dans l'original non plus (pas de `0073bdf4`/`0065ced4` ; le slot
  `+0x50` de sa vtable `019341a0` est `0073b7a4`, chargement de sprite). Le
  client le dessine hors liste triée (`extra`) : à revoir si un essai le
  montre encore.
- Réinsertion « devant les clés égales » (0052fd10) exacte : notre tri est
  stable, l'écart est d'une colonne au plus.

## Commandes

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /home/yatomi/tmp/ghidra_proj_v1coll
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /home/yatomi/tmp/ghidra_proj_v1coll iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71f2d8
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /home/yatomi/tmp/ghidra_proj_v1coll iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript MemVal.java 0x1665c40 0x1665c44
cargo test --locked -p reborn-app loading::
./dev check
```
