# Relais `pose-habitat` — écart H1

**Résultat : pas de changement de valeur proposé.** Rejeu complet de la
chaîne décodée : le cœur suit le binaire (`004d68c0` / `00498d84` →
`004da8c4` → `00531dc4` → `0065d4f0` ×2) et rend la même case que lui
sur le profil neuf du cache, **`(8, 3)`**. Un seul écart de comportement
a été corrigé (cas limite sans case déverrouillée). Le reste du chemin
dupliqué dans la consigne (`0x801`, `0065d37c`) n'appartient pas à la
pose de l'habitat.

Sources : [97-pose-habitat.md](../../research/97-pose-habitat.md).

## Commandes exactes

```bash
git status -sb
./dev doctor
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
cargo test -p reborn-core village::
cargo test -p reborn-core placement_tests
```

Sortie du diagnostic : `Contrôle P19 depuis [4, 7] vers (8,3), sans achat.`
Le test `placement_tests::fresh_profile_replay_proposes_8_3` rejoue la
même grille (98 × 98 à `0x401`, parcelles `(0,0)` et `(7,0)`, mur 3 × 3
en `(4,3)`, routes en `x = 7` et `y = 6`) et fixe `(8, 3)`.

## Ce qui a été fait

1. **Décodage et relecture** en décompilation et en assembleur
   (`llvm-objdump`) de : `004c45d8` (sélection du fichier de carte),
   `004bba68` (lecture et filtre de création), `0065d37c` (un seul
   appelant `006cc8b0`, masque `0x801` : circuit des personnages),
   `004d68c0` et `00498d84` (création de l'aperçu et confirmation),
   `00497504`, `00714304`, `004da8c4`, `00531dc4`, `0065d4f0`,
   `0065bfd0`/`0065c000`, `0073b570`, `00665054`, `0073bdf4`.
2. **Correction sourcée** dans `crates/reborn-core/src/village.rs` :
   `market_anchor` rendait `None` quand aucune empreinte n'était libre du
   bit `0x400` ; `00531dc4` conserve alors l'origine bornée et enchaîne
   les deux recherches. Corrigé.
3. **Tests déterministes** ajoutés dans `village.rs`
   (`placement_tests`) : ordre des essais (`+j` avant `-j`, `+i` avant
   `-i`, colonne d'abord), limite exclusive en `i` et inclusive en `j`,
   limite nulle, mode strict, départage du plus proche (`x` puis `y`),
   seconde recherche à 100, rejeu du profil neuf.

## Comparaison visuelle privée

Aucune capture de l'original n'est exécutable ici (pas d'émulateur, pas
de sauvegarde du profil). La case proposée **reste `(8, 3)` avant et
après** ; le décalage signalé reste donc ouvert à ce stade.

## Ce qui reste non vérifié

- Les valeurs au lancement de `UI+0xa14` et de `w20` (`004c45xx`) : si la
  branche filtrée de `004bba68` est prise avec le seuil 41, les objets
  situés dans le carré `42 × 42` (dont le mur en `(4,3)` et les routes)
  ne sont pas créés et la proposition devient `(4, 3)`. Les captures de
  l'original montrent ces objets autour de l'habitat, ce qui va contre
  ce filtre, sans preuve par lecture.
- La branche `004c6014` (`00832a04`/`00832a34`) : un déverrouillage
  supplémentaire déplacerait la case la plus proche.
- Le retour de `004ba74c` sur une sauvegarde de profil neuf.
- La comparaison à l'original et l'essai du propriétaire.

## Entrées `UNKNOWNS` proposées

- **U0xx** — Valeurs de `UI+0xa14` et de `w20` (`004c45xx`) au démarrage
  d'un profil neuf : elles décident si le filtre de création de
  `004bba68` s'applique (puis quel seuil 41/55/69/97).
- **U0xx** — Exécution de `004c6014` sur ce profil et contenu de
  `00832a04`/`00832a34` : déverrouillages supplémentaires éventuels.
- **U0xx** — Case attendue de l'original pour l'écart H1 : aucune valeur
  chiffrée n'est consignée dans le dépôt ni dans le journal local.

## Interface attendue côté client

Aucune modification de `crates/reborn-app/src/loading/village.rs` n'est
nécessitée par ce lot : `tutorial::first_habitat_anchor(&map, &elements,
model, cell)` garde sa signature et son résultat `(8, 3)` sur le cache.
Le point de branchement reste la case de départ passée par le client
(`GRID.cell(CENTER)`), qui doit suivre `00497504` sur la caméra réelle.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Depuis le logo : six répliques, attendre le zoom, Menu, Boutique, clic
sur la bande verte de la carte. Le journal affiche
`Contrôle P19 depuis [4, 7] vers (8,3), sans achat.`

Aucun résultat n'est déclaré validé : seul le propriétaire tranche.
