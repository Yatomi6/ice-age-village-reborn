# Relais — chargement-images-6

## Résultat

- **Source unique de l'écran studios** : capture propriétaire hors dépôt
  `~/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png`
  (1914 × 1048, Waydroid). **Ce n'est pas un asset de l'APK** (recherche 173).
  Aucun octet n'entre dans Git : l'image ne vit que dans le cache local.
- **Boîte du viewport du jeu** dans la capture (le cadre noir Waydroid est
  retiré) : **1863 × 1048 px à (25, 0)**, ratio 16:9 exact. Le bloc logos y
  mesure **1361 × 216 px à (244, 425)** (dans la capture entière : 269, 425,
  conforme au relevé de l'intégrateur ; trim stable de fuzz 1 % à 25 %).
- **Ratio retenu** : largeur du bloc = **1361/1863 = 0,730541** de la largeur
  de l'écran ; hauteur déduite du ratio de la **texture** (jamais une constante).
  Le bloc est centré (centre mesuré à 0,4962 ; 0,5086 du viewport).
- **Extraction** (rejouable, garde-fou : si la capture est absente, rien n'est
  écrit ; découpe native, aucun rééchantillonnage) :

  ```bash
  SRC="$HOME/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png"
  DST=/var/tmp/reborn-p55.qVWSpREh/splash/studios.png
  [ -f "$SRC" ] && magick "$SRC" -crop 1361x216+269+425 +repage "$DST"
  ```
- **Client** (`crates/reborn-app/src/loading/ecran_demarrage.rs`) :
  `EcranDemarrage::load` lit `splash/studios.png` **si présent** ; `draw_studios`
  peint le fond blanc puis l'image **centrée** à l'échelle mesurée. Fichier
  absent → écran blanc actuel + une ligne de journal `eprintln!`. Phases,
  durées, écran Gameloft et chargement : **inchangés**. `splash/logo.png`
  (logo Gameloft + « 25 ») n'est toujours pas peint ici.
- `crates/reborn-app/src/main.rs` : seule la ligne de journal annonçant l'écran
  studios est rectifiée (elle affirmait « image extraite de l'APK », ce qui est
  faux depuis la recherche 179).
- Détail : [recherche 179](../../research/179-chargement-images-6.md).

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-app demarrage` :
  **7 tests réussis** (dont 4 nouveaux : échelle 960 × 600 → 701,32 × 111,30 ;
  955 × 522 → 697,66 × 110,72 ; absence de fichier → aucun rectangle ; lecture
  du cache seulement si `splash/studios.png` existe).
- **Contrôle visuel réel** (hors dépôt) sur la session Wayland courante :
  fenêtre du jeu 476 × 259 → bloc mesuré **348 × 55 à (64, 102)**, calculé
  347,7 × 55,2 à (64,1 ; 101,9) ; moyenne du bloc 0,679/0,788/0,871 = celle de
  l'image. Les logos **FOX DIGITAL ENTERTAINMENT** et **Blue Sky STUDIOS**
  s'affichent centrés sur blanc. Captures de travail supprimées.
- `./dev check` : lancé une fois en fin de lot (résultat ci-dessous).
- **Non fait** : essai du propriétaire.

## Interdits respectés

Seuls `crates/reborn-app/src/loading/ecran_demarrage.rs`,
`crates/reborn-app/src/main.rs` (journal), `research/179-chargement-images-6.md`
et ce relais sont modifiés. Aucun asset propriétaire dans le dépôt.

## Inconnues à transmettre à l'intégrateur

- **U014** (à réécrire) : l'image de l'écran studios est absente de l'APK ; la
  source est désormais une **capture propriétaire hors dépôt**, découpée dans le
  cache local en `splash/studios.png` (1361 × 216). Sans ce fichier, le client
  affiche le fond blanc seul. Préciser que `data_downloader_spash_logo.png` est
  le logo Gameloft + « 25 ».
- **U039** (nouvelle) : l'image studios du cache locale est une **capture**
  (mise à l'échelle d'affichage 16:9 de l'original), pas l'asset d'origine : sa
  résolution native exacte et son éventuel dégradé de fond restent inconnus.
  Le léger décalage mesuré du bloc (±0,4 % horizontal, ±0,9 % vertical) n'est
  pas interprété ; le client centre exactement.
- **U026** (maintenir ouvert) : minima Linux de 1 000 ms par phase.
- **U028** (maintenir ouvert) : ordre visuel Gameloft → studios → chargement →
  P55 observé, chemin natif non établi.
- **Import (hors périmètre)** : `reborn-import` extrait encore `splash/logo.png`,
  inutilisé par le client ; aucune commande d'extraction de `splash/studios.png`
  n'existe (la capture est hors APK, la commande manuelle ci-dessus suffit).
