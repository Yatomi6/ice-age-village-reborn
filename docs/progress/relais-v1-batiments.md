# Relais `v1-batiments` — V1, les occupants marchent sur l'habitat posé

**Résultat : les trois suspects de la consigne sont fidèles au binaire.**
L'écart est un appel manquant : `0070bdd0` (début de l'effet d'arrivée de
l'habitat) appelle `0070f130` → `0073bdf4` → `0065ced4`, qui occupe la grille
avec l'empreinte et le masque de l'habitat. Le client lançait l'effet sans
jamais écrire la grille : les marcheurs traversaient le bâtiment.

Sources : [116-v1-batiments.md](../../research/116-v1-batiments.md).

## Les trois suspects, tranchés par le binaire

1. **Le `2` de la table `(2, _)`** : ce sont les 76 tuiles `ld_water*`
   (type 2, sous-type 5, `v144 = 2`, 5 × 5) — de l'eau, aucun bâtiment. Et
   sur le profil neuf **aucune case ne vaut `2`** : hors des deux parcelles
   `7 × 7`, `0065ce10` les laisse à `0x402`, que `tst w0, #0x400` ferme.
   `cmp w0, #0x2` reste donc tel quel (fidèle), sans effet ici.
2. **L'empreinte inversée** : c'est le sens du binaire. `00714304` (aperçu) et
   `0073d0ec` (objets de carte) prennent `+0x288 = modèle+0x13c` et
   `+0x28c = modèle+0x13a`, alors que `006658e4` lit `+0x13a` puis `+0x13c`
   (`model.width` puis `model.height`) : `width: model.height, height:
   model.width` est exact. `0073c23c` projette bien `(x + +0x288, y + +0x28c)`.
3. **L'ordre parcelles → libération → objets** : c'est celui de `004bba68`
   (étape 2 `0065cf68(…, 7, 7, 0x400)`, étape 3 `0049814c` + `0073c23c`), sans
   libération postérieure.

## Ce qui a été fait

- `crates/reborn-app/src/loading/walkers.rs` : `Herd::occupy` (0073bdf4 →
  `0065ced4`, mask OU et bit vide retiré, aucun compteur) et `mask()` (0073b304
  et 0073b570). Test `a_placed_habitat_occupies_the_grid_and_stops_the_step` :
  l'habitat occupe ses 4 cases, le pas vers lui est refusé, le reste de la
  grille ne bouge pas, une route `0x802` posée dessus reste franchissable.
- `crates/reborn-app/src/loading/village.rs` : `Footprint` retenue au
  chargement (`modèle+0x13c` × `modèle+0x13a`, masque `0073b570`) et appliquée
  une seule fois par `begin_arrival` (0070f130 n'est appelé qu'au début de
  l'effet). L'aperçu seul reste hors grille, comme dans le binaire.

## Contrôles

- Sonde temporaire retirée sur le cache `/var/tmp/reborn-p55.qVWSpREh`
  (`ani_sloth` 4 × 4, masque `0x46`, case `(8, 3)`) : 15 000 images,
  **84 cases visitées dont 16 dans l'empreinte avant**, **71 cases et 0 image
  dans l'empreinte après**. Cases visitées toujours `0x001` (parcelle) ou
  `0x802` (route).
- Rejeu de la grille du profil neuf : aucun `2`, aucun `0x801`.
- `cargo test --locked -p reborn-app loading::` : 41 tests, 0 échec.
- `./dev check` : voir ci-dessous. Aucune capture (consigne) : le propriétaire
  juge l'écran.

## Ce qui reste ouvert

- La méthode `+0x48` de la vtable `01933b30` (habitat arrivé) est `00709c38`,
  absente du dump : le portage de l'empreinte pour cette classe précise n'est
  pas relu. On applique la règle de `00714304`/`0073d0ec`, déjà utilisée
  partout et cohérente avec le `(8, 3)` rejoué en 97.
- Retrait d'un habitat (revente) : le client n'a pas ce parcours.

## Commandes

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
cargo test --locked -p reborn-app loading::
./dev check
```
