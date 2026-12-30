# 173 — Écran studios : l'image employée est un logo Gameloft (pas l'écran studios)

Lot `chargement-images-5`, tranche 1 (démarrage), worktree
`agent/chargement-images-5` sur `main` = `9524618`, corrigé après le retour du
propriétaire : « l'écran studios ne contient pas Gameloft ».

## Constat 1 — l'image studios actuelle est le logo GAMELOFT + « 25 »

- `splash/logo.png` du cache est **identique octet pour octet** à
  `res/drawable/data_downloader_spash_logo.png` de l'APK (`cmp`, 60 700 octets).
- Son contenu 568 × 188 (`x 216..784`, `y 220..408` dans une image 1000 × 625)
  montre **deux marques** : le logotype `GAMELOFT` et l'emblème anniversaire
  `25`. Ce n'est donc pas l'écran studios décrit par le propriétaire (fond
  blanc, « FOX DIGITAL ENTERTAINMENT » à gauche, « Blue Sky STUDIOS » à
  droite — [recherche 162](162-chargement-images-3.md)).
- Le layout `res/layout/gi_layout_logo.xml` qui référence ce drawable
  (`scaleType = 6` = `CENTER_CROP`) porte en outre
  `@color/gi_gameloft_logo_background_color` : c'est la **planche Gameloft**,
  cohérente avec le lot 4. Le lot précédent l'avait déjà noté ; la consigne du
  lot 5 a nonetheless supposé que ce drawable était l'écran studios.

## Constat 2 — aucun drawable studios dans l'APK ni dans les données

- `unzip -l` : aucun `res/drawable*` avec `fox`, `blue`, `sky`, `studio`
  (seuls des drawables publicitaires ou `libiceage.so`).
- `classes*.dex` (8 dex) : aucune chaîne `spash_logo`, `blue sky`,
  `fox_digital`, `bluesky`.
- `~/tmp/reborn-exports/all.txt` (dump natif) : aucune occurrence de
  `studio`, `blue sky`, `fox digital`, `spash`.
- Données extraites : 275 textures (dont 70 `.pak`), aucune n'est un visuel à
  dominante blanche avec logos (balayage luminance et montage visuel des 12
  meilleures candidates : images de neige, onglets, éclats, aucune marque).
  `blobs/` ne contient aucun PNG ; `panels/` un seul `.bin`.
- Variantes qualifiées `data_downloader_title_logo.png` (défaut et `xlarge`)
  et `gi_logo_tittle_horiz.png` : toutes des logos **Gameloft** monochromes.
- Le slideshow `data_downloader_slideshow_image_4.png` est une scène de Sid
  (pas un écran de logos).

**Conclusion :** l'écran studios (Fox / Blue Sky) existe dans le jeu original
mais son image **n'est pas livrée** dans l'APK ni dans les données extraites
(probablement un asset du paquet de données en ligne). Rien ne doit être peint
à sa place tant que l'asset n'est pas retrouvé : c'est l'entrée U014.

## Ce qui a été fait

- `crates/reborn-app/src/loading/ecran_demarrage.rs` : `draw_studios` ne peint
  plus le logo Gameloft 25 ; il pose seulement le **fond blanc** observé par
  le propriétaire (provenance : essai propriétaire, recherche 162), commenté
  avec la référence de l'asset manquant. Le chargement de `splash/logo.png`
  dans `EcranDemarrage::load` est retiré (il ne servait qu'à cet écran).
- La phase `Studios` et ses 1 000 ms restent dans la séquence ; phases
  Gameloft et chargement inchangées.
- Tests : ordre Gameloft → Studios → Chargement → P55, et minima de 1 000 ms
  par phase (`cargo test --locked -p reborn-app demarrage` : 3 réussis).

## Limites

- Aucun visuel de l'écran studios, donc écran blanc entre Gameloft et le
  chargement dans le client ; à combler quand l'image source sera trouvée.
- L'import extrait encore `splash/logo.png` (côté `reborn-import`, hors
  périmètre de ce lot : à demander à l'intégrateur).
