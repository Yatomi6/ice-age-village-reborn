# Relais · lot `b7-croix` — la croix de fermeture de la boutique

Écart traité : **B7** ([ecarts-tutoriel.md](ecarts-tutoriel.md)) — « la croix de
fermeture de la boutique n'est pas correcte au niveau UI ». Note de décodage :
[157-b7-croix.md](../../research/157-b7-croix.md).

## Acquis

- La croix est la **fiche 5** de `19_019` : id 12 (le même id que la croix de
  P6, research/117), `x 919`, `y 52`, parent 95, planche `200` = `28_000`,
  frame **12** (54×54 : FillRect rouge `0xffff0000` + deux images), animation
  `-1`, frame appuyée mot 20 = **32**.
- Le défaut était l'**ordre de dessin** : la fiche 5 était dans `STATIC_ROWS`
  en deuxième position, donc peinte avant le fond du panneau (fiche 83) qui la
  recouvrait. Elle sort de la liste statique et `draw` la peint en dernier, avec
  la frame 32 pendant l'appui.
- Zone cliquable : disque inscrit dans les bounds de la frame 12 (`disc_hit`),
  `Release::Close` au relâchement.
- Deux pistes écartées avec mesure : fiche 185 (planche 401 = `32_001`, vide
  dans le cache → `Market::load` rendait `None`, le client tombait sur la
  coquille de diagnostic) et fiche 184 (frame 157 de `24_004` = 136×57, une
  bande, pas une croix).
- Tests : `cargo test --locked -p reborn-app market` → 4 passés.

## Blocage en cours (B7 non résolu)

- La frame 12 de `28_000` est un **carré rouge 54×54** avec une croix blanche :
  ses coins restent visibles. Le propriétaire attend un bouton **rond**, la
  croix devant passer **sous** une autre interface (essai du 31 décembre).
- Candidat au masque : **fiche 82** de `19_019` (id 214, `x 918`, `y 54`,
  `28_002` frame 102, bounds 63×65) — non dessinée aujourd'hui — mais son
  unique module est un `FillRect` blanc 431×150 avec drapeau `0x40`, que le
  client ne sait pas rendre (rectangle plein) : à trancher avec le
  propriétaire (anneau blanc ou coin arrondi du panneau).
- La croix est donc revenue à sa place d'origine dans `STATIC_ROWS`, **avant**
  le fond du panneau (fiche 83), comme la croix de P6 passe avant son fond.

## Limites et suite

- Le changement d'étape après `Release::Close` (`Stage::Market` → village) vit
  dans `hud.rs`, **interdit à ce lot** : `_ => return false` y absorbe encore
  `Close`. La croix s'affiche et répond au clic, mais ne ferme pas encore la
  boutique : 3 lignes dans `hud.rs` pour l'intégrateur.
- Vérification à l'écran non concluante de mon côté : P19 n'est atteint
  qu'après plusieurs écrans du tutoriel (intro, niveau, récompenses), et mes
  captures s'arrêtaient avant. L'essai du propriétaire reste la preuve visuelle.

## Entrées `UNKNOWNS` à ajouter (fichier interdit à ce lot)

1. **Fiche 223 de `19_019`** (id 184, `x 560`, `y 24`, planche 401 = `32_001`,
   frame 39, mot 20 = 311, parent 0) : second bouton de la barre haute de P19,
   rôle et action non identifiés.
2. **`00552bd4`** (zone cliquable de la croix) : adresse absente du dump ; la
   règle du disque inscrit dans les bounds de la frame est adoptée par défaut,
   sans preuve décompilée.
3. **Fermeture de P19** : fonction qui ramène `Stage::Market` au village après
   un clic sur la fiche 185, non décodée (à câbler dans `hud.rs`).
