# Relais `v1-placement` — V1, placer les deux occupants

**Résultat : les deux acteurs sont deux placements distincts, chacun à sa
case, et les deux marchent.** Le propriétaire avait deux symptômes — les deux
personnages sur la même case, un seul qui marche — et une seule cause : un
acteur était repéré par son **rang dans la liste triée des placements**, que
l'insertion du second acteur décale.

Sources : [111-v1-placement.md](../../research/111-v1-placement.md).

## Ce qui est établi

1. **`0071ee64` décompilée** (absente du dump, copie jetable du projet Ghidra
   `/home/yatomi/tmp/ghidra_proj_v1place`, `-noanalysis`) : `+0x310` nul envoie
   directement en `LAB_0071f0bc` ; le reste de la machine d'état confirme 108,
   plus `LAB_0071f080` qui compare `+0x274` au slot `+0xa8` et rappelle
   `0073b768` (réinsertion dans la liste triée).
2. **La recherche de case part bien de la case de l'acteur** :
   `LAB_0071f0bc` passe `(short)param_1[0x1c]` et `param_1[0x1c] >> 0x10` à
   `0071f2d8` puis à `0065d4f0` (masque `0x6f0`, surcharge `0x6f4`, limite
   `0xffffffff`), c'est-à-dire `+0xe0`/`+0xe2`. Aucune origine commune.
3. **L'original n'a pas de grille d'occupation pour les acteurs** : ni
   `0065d4f0`, ni `0073c23c` (`+0xe0`, `+0xe2`, `+0x240`, `+0x244` seulement),
   ni `0071b508` n'écrivent dans la grille `UI+0x458`. La case trouvée n'est
   donc pas marquée ; le client ne l'a pas fait non plus.
4. **La cause du défaut** : `006cc45c` insère les acteurs un par un après le
   tri des objets. Sur le cache du propriétaire, l'acteur 1 (clé `0x30cbfff`)
   s'insère devant l'acteur 0 (`0x30cc000`) : l'acteur 0, mémorisé en 173,
   désignait alors le placement de l'acteur 1. La feuille 3 se dessinait à la
   position de l'acteur 0 (donc sur une même case au chargement) et la
   feuille 5 restait figée : « un seul semblait marcher ».
5. **`005328a4`** : cas 0 → indice 5 puis `00532b50` (+0x354 = 1), cas 1 →
   indice 3 puis `00532b50`, cas 2 → indice 4 sans activation. Les deux seuls
   acteurs visibles sont bien l'acteur 0 et l'acteur 1.

## Ce qui a été fait

- `crates/reborn-app/src/loading/village.rs` : `Placement` porte
  `walker: Option<usize>` (rang dans le `Herd`) ; `insert_sorted` (0052fd10)
  insère clé et placement d'un seul geste ; `shown` (00551f60) rend la
  position et l'animation du marcheur porté, sinon celles de l'objet fixe.
  Le dessin n'utilise plus d'indice de liste.
- `crates/reborn-app/src/loading/walkers.rs` : `Walker::at` supprimé.
- Trois tests : `a_sorted_insert_keeps_each_actor_on_its_own_placement`
  (village), `both_actors_walk_from_distinct_cells` et
  `a_placement_shows_the_walker_it_carries` (walkers).

## Contrôle en marche

Journal temporaire (retiré du dépôt) sur `/var/tmp/reborn-p55.qVWSpREh` :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
```

- chargement : `placement 173 porte le marcheur 1 feuille 3`,
  `placement 174 porte le marcheur 0 feuille 5` ;
- `0065d4f0` dépose l'acteur 0 de `(10,7)` sur `(10,6)` et l'acteur 1 de
  `(4,13)` sur `(4,6)` — cellules distinctes ;
- chaque image trace les deux feuilles à des positions différentes et toutes
  deux avancent (1 548 images tracées par acteur, aucune case commune).

## Ce qui reste ouvert

- **V1-f — tri dynamique** : `0073b768` réinsère l'acteur dans la liste triée
  à chaque changement de case (`+0x274` comparé au slot `+0xa8`) ; la liste
  des placements garde l'ordre du chargement. Sans effet sur la case occupée.
- **V1-e — salutation** : branche sociale de `0071ee64`, inchangée.
- Cas court de la branche d'inactivité (`+0x2f4 == variante*9 + 4` et
  `00856934`) non repris : la direction de repos de variante 0 ne produit
  jamais l'animation 4, l'écart n'a pas d'effet visible ici.

## Commandes

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /home/yatomi/tmp/ghidra_proj_v1place
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /home/yatomi/tmp/ghidra_proj_v1place iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71ee64
cargo test --locked -p reborn-app loading::
./dev check
```
