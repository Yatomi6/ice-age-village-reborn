# Relais — chargement-images-5

## Résultat

- `draw_studios` applique désormais le `CENTER_CROP` (`scaleType = 6`) de
  `res/layout/gi_layout_logo.xml` : `scale = max(screen_w / 1000, screen_h / 625)`,
  image centrée sur fond blanc, via `center_crop_geometry`
  (`crates/reborn-app/src/loading/ecran_demarrage.rs`).
- Le contenu opaque (568 × 188, `x 216..784`, `y 220..408`) passe de ~15 % à
  **30,1 %** de la hauteur à 960 × 600 (boîte `x 207,36..752,64`,
  `y 211,20..391,68`) et **34,4 %** à 955 × 522 (`x 206,28..748,72`,
  `y 172,66..352,20`).
- Identité de l'image confirmée : `splash/logo.png` est identique octet pour
  octet à `res/drawable/data_downloader_spash_logo.png` de l'APK ; son contenu
  montre deux marques côte à côte : le logotype **GAMELOFT** et l'emblème **25**
  (anniversaire). Ce n'est pas un logo « skydive » nommé comme tel ; c'est le
  seul drawable de logo après `gameloft_logo` et le seul cité par
  `gi_layout_logo.xml`. Le nom employé par le propriétaire est donc à
  rapprocher de ce contenu (entrée UNKNOWNS proposée).
- Phases Gameloft et chargement, et minima de 1 000 ms par phase : **inchangés**.
- Détail et chiffres : [recherche 173](../../research/173-chargement-images-5.md).

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-app demarrage` :
  5 tests réussis (dont 3 ajoutés : échelle/`dest`/`origin` du `CENTER_CROP`
  pour 960 × 600 et 955 × 522, boîte du contenu, ordre Gameloft → Studios →
  Chargement → P55).
- `rustfmt --edition 2021 --config skip_children=true --check` passe sur le
  fichier Rust modifié.
- `./dev check` : voir la ligne « ./dev check » du message de livraison.
- Aucune comparaison visuelle avec l'original ni essai propriétaire dans ce lot.

## Interdits respectés

- Aucun autre fichier de `crates/`, `tools/`, ni `PROGRESS.md`, `UNKNOWNS.md`,
  `board.md`, `docs/prompts/**` modifié. Aucun asset propriétaire au dépôt.

## Inconnues à transmettre à l'intégrateur

- **U014** : compléter par le contenu réel de `data_downloader_spash_logo`
  (logotype Gameloft + emblème « 25 ») affiché après la phase Gameloft, alors
  que le propriétaire le nomme « logo skydive » ; le lien entre ce nom et le
  drawable n'est pas établi.
- **U026** : maintenir ouvert (minima Linux de 1 000 ms par phase, durée native
  inconnue).
- **U028** : maintenir ouvert (ordre visuel Gameloft → studios → chargement →
  P55 observé, chemin natif non établi).
