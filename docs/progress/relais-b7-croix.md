# Relais · lot `b7-croix` — la croix de fermeture de la boutique

Écart traité : **B7** ([ecarts-tutoriel.md](ecarts-tutoriel.md)) — « la croix de
fermeture de la boutique n'est pas correcte au niveau UI ». Note de décodage :
[157-b7-croix.md](../../research/157-b7-croix.md).

## Acquis

- La croix est la **fiche 185** de `19_019` : id 201, `x 715`, `y 24`, racine 0,
  planche `401` = `32_001`, frame **38**, animation `-1`, `+0x14 = 1`, mot 20 = 0
  (aucune frame appuyée). Racine 0 : le disque déborde du coin haut-droit du
  panneau, sans découpe.
- `crates/reborn-app/src/loading/market.rs` : validation stricte de la fiche au
  chargement, frame 38 chargée dans la couche 401, dessin **après tout le
  contenu** de `draw`, test de hit en **disque inscrit** dans les bounds
  (`disc_hit`), nouveau `Release::Close` sur le relâchement dans le disque.
- Deux tests déterministes sans cache ; `cargo test --locked -p reborn-app
  market` : 4 tests passés. `./dev check` lancé une fois à la fin.

## Limites et suite

- Le changement d'étape après `Release::Close` (`Stage::Market` → village) vit
  dans `hud.rs`, **interdit à ce lot** : la branche `_ => return false` y
  absorbe encore `Close`. C'est la retouche à faire par l'intégrateur pour que
  la croix ferme réellement la boutique.
- Vérification à l'écran non obtenue : la fenêtre du jeu était masquée par le
  terminal (`grim` ne capture que le visible) et `xvfb-run` n'est pas installé
  sur cette machine. L'essai du propriétaire reste la preuve visuelle.

## Entrées `UNKNOWNS` à ajouter (fichier interdit à ce lot)

1. **Fiche 223 de `19_019`** (id 184, `x 560`, `y 24`, planche 401 = `32_001`,
   frame 39, mot 20 = 311, parent 0) : second bouton de la barre haute de P19,
   rôle et action non identifiés.
2. **`00552bd4`** (zone cliquable de la croix) : adresse absente du dump ; la
   règle du disque inscrit dans les bounds de la frame est adoptée par défaut,
   sans preuve décompilée.
3. **Fermeture de P19** : fonction qui ramène `Stage::Market` au village après
   un clic sur la fiche 185, non décodée (à câbler dans `hud.rs`).
