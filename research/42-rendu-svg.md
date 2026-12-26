# 42 — Export SVG déterministe des scènes `reborn-render`

## Objectif et périmètre

Exporter les commandes de dessin de `reborn-render` en SVG lisible, sans
lancer le client et sans dépendance nouvelle. Le rendu reste une
recomposition des mêmes `Draw` que le client : calques, ordre de profondeur
inversé sur les clés égales, poses BSPRITE, glyphes Unicode, repères HUD et
transitions proviennent de [`compose`](../crates/reborn-render/src/lib.rs).

## API

Module `crates/reborn-render/src/svg.rs`, réexporté par la racine de crate :

- `SvgOptions` : `window: [u32; 2]` (taille et `viewBox`), `background:
  Option<[u8; 3]>`, `textures: &[SvgTexture]`. `SvgOptions::new(window)` donne
  un fond transparent et aucune image de texture.
- `SvgTexture` : `id: u32`, `href: &str`, `size: [u32; 2]`. L'appelant fournit
  une référence d'image (chemin ou data URI) et les dimensions de l'atlas.
  Aucun octet d'image n'est lu par la crate.
- `scene_to_svg(view, items, options) -> String` : compose les `Item` avec le
  même tri et les mêmes règles que `compose`, puis écrit un SVG groupé par
  calque (`<g class="layer" data-layer="...">`) et par élément
  (`<g class="item" data-item="..." ...>`).
- `draws_to_svg(draws, options) -> String` : exporte directement une liste de
  `Draw` déjà composée, dans l'ordre du peintre, sans groupes de calques.

Code de test : `crates/reborn-render/src/svg.rs` (`#[cfg(test)]`).

## Contenu du SVG

- En-tête XML 1.0 UTF-8, racine `<svg xmlns="http://www.w3.org/2000/svg">`
  avec `width`, `height` et `viewBox` entiers.
- `<rect id="background">` optionnel.
- `<defs>` avec un `<clipPath id="clip-N">` par commande utilisant une
  texture image.
- Attributs de diagnostic stables : `data-layer`, `data-depth`, `data-item`,
  `data-kind` (`frame`, `animation`, `text`), `data-frame` ou
  `data-animation`/`data-elapsed-ms`/`data-tick-ms`/`data-plays` selon le cas,
  `data-align` et `data-string` (texte Unicode d'origine échappé en XML),
  `data-origin`, `data-scale`, `data-effect-alpha`, `data-effect-offset`,
  puis pour chaque commande `data-index`, `data-texture`, `data-source`,
  `data-destination`, `data-flags`, `data-alpha` et `opacity`.
- Sans image de texture correspondante : un `<rect>` placé sur la boîte de
  destination, couleur dérivée de l'identifiant de texture
  (`id.wrapping_mul(0x9E37_79B9)`, canaux 96 à 223).
- Avec image : `<image href="..." clip-path="url(#clip-N)" transform="matrix(...)">`
  sur l'atlas entier, la matrice affine projetant le rectangle source vers la
  boîte de destination. Les flags 1 et 2 miroir X et Y, le flag 4 quart de
  tour horaire, avant l'échelle non uniforme par axe. Cette convention reprend
  `module_placement` et la permutation de taille de `Painter::frame` de R2
  ([37-reborn-render](37-reborn-render.md), [32-rendu-animations](32-rendu-animations.md)).
- Nombres formatés à 3 décimales au maximum, zéros finaux supprimés, `-0`
  ramené à `0`. Aucun horodatage, identifiant aléatoire ni ordre de table de
  hachage n'entre dans la sortie.

Confiance élevée sur la structure XML produite et sur la correspondance des
matrices avec les flags internes (test exhaustif des 8 combinaisons de flags
0 à 7 sur les quatre coins source). Confiance moyenne sur le rendu visuel
comparé au client, non vérifié sur des textures réelles dans cette tâche.

## Validité et déterminisme

- Les valeurs de texte et d'attribut sont échappées (`&`, `<`, `>`, `"`, `'`,
  saut de ligne, tabulation) ; les caractères de contrôle interdits par XML 1.0
  sont remplacés par U+FFFD.
- Une commande dont une coordonnée ou alpha n'est pas fini est omise.
- Deux appels avec les mêmes entrées et options donnent des chaînes égales
  octet pour octet (test unitaire).
- La sortie ne dépend d'aucun fichier, cache, horloge, réseau ou GPU.

## Limites

- Le SVG n'embarque pas les pixels des atlas : il référence les images
  fournies par l'appelant, ou dessine des rectangles colorés de diagnostic.
- Les primitives vectorielles, palettes et remappages dynamiques restent hors
  périmètre, comme pour `compose`.
- Le texte reste un ensemble de glyphes BSPRITE (pas de `<text>` avec une
  police système) ; la chaîne Unicode est conservée dans `data-string` pour
  les revues et comparaisons.
- Les éléments dont aucun module valide ne produit de commande n'apparaissent
  pas dans le SVG.
- Aucun contenu propriétaire (asset, `.LANG`, sauvegarde) n'est ajouté au
  dépôt ni requis par les tests.
