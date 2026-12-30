# 173 — Écran studios (`data_downloader_spash_logo`) en `CENTER_CROP`

Lot `chargement-images-5`, tranche 1 (démarrage), worktree
`agent/chargement-images-5` sur `main` = `9524618`.

## État de départ

- Le lot 4 affichait l'image studios entière à 50 % de la hauteur de l'écran.
- L'image `splash/logo.png` fait 1000 × 625 ; son contenu opaque occupe
  `568 × 188` à `x 216..784`, `y 220..408` (mesuré : `magick -trim` donne
  `572x194+213+217`, bords anticrénelés compris). Le contenu tombait donc à
  ~15 % de la hauteur : illisible, d'où le retour « pas le logo juste après ».

## Source de la géométrie

- `res/layout/gi_layout_logo.xml` : `ImageView` `src=@drawable/data_downloader_spash_logo`,
  `scaleType = 6` = `CENTER_CROP` (déjà relevé au lot 4, recherche 168).
- `draw_studios` applique donc `scale = max(screen_w / 1000, screen_h / 625)`,
  image centrée sur fond blanc (`center_crop_geometry` dans
  `crates/reborn-app/src/loading/ecran_demarrage.rs`).
- Ce n'est plus une observation mais la géométrie du `scaleType` déclaré.

## Identité de l'image — vérifiée

- `unzip -p ~/apks/iav-orig-resign.apk res/drawable/data_downloader_spash_logo.png`
  est **identique octet pour octet** à `splash/logo.png` du cache
  (`cmp` : identique, 60 700 octets).
- Le contenu 568 × 188 montre **deux marques côte à côte** : le logotype
  `GAMELOFT` (emblème « G » + mot) et l'emblème anniversaire `25` en dégradé
  arc-en-ciel. Ce n'est donc pas un logo « skydive » à proprement parler ;
  c'est le seul drawable de logo après `gameloft_logo` et le seul référencé par
  `gi_layout_logo.xml`. Le propriétaire l'appelle « logo skydive » ; identité
  exacte consignée pour l'intégrateur (UNKNOWNS).

## Boîte du contenu après `CENTER_CROP`

| Écran | `scale` | `dest` | `origin` | boîte du contenu | part de hauteur |
|---|---|---|---|---|---|
| 960 × 600 | 0,96 | 960 × 600 | (0, 0) | x 207,36..752,64 ; y 211,20..391,68 (545,28 × 180,48) | 30,1 % |
| 955 × 522 | 0,955 | 955 × 596,875 | (0, −37,4375) | x 206,28..748,72 ; y 172,66..352,20 (542,44 × 179,54) | 34,4 % |

Le contenu est centré horizontalement (milieu de l'image = 500 px) et à 1,5 px
près verticalement (milieu du contenu 314 px pour une image de 625 px).

## Ce qui n'est pas touché

- Phase Gameloft (dégradé APK + `gameloft_logo.png` en `CENTER_CROP`) et phase
  chargement (Sid + bande + barre) : inchangées.
- Minima de 1 000 ms par phase : inchangés (choix de lisibilité, U026).

## Tests

`bash tools/agent.sh env cargo test --locked -p reborn-app demarrage` : 5 tests
réussis. Ajoutés : échelle et `dest`/`origin` du `CENTER_CROP` pour 960 × 600 et
955 × 522, boîte du contenu (ratio de hauteur et confinement dans l'écran), et
ordre des quatre phases Gameloft → Studios → Chargement → P55.

## Limites

- Aucune comparaison visuelle avec l'original, aucun essai du propriétaire dans
  ce lot.
- La correspondance entre le nom donné par le propriétaire (« skydive ») et le
  contenu réel (Gameloft + « 25 ») reste ouverte.
