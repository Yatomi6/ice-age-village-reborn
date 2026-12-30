# 168 — Logos et séquence de démarrage

## Constat

Le propriétaire a observé l'ordre « Gameloft sur dégradé → studios sur blanc →
chargement → P55 » et n'a pas vu l'image studios lors de l'essai précédent.
Cet ordre est une observation de l'essai, pas une preuve du chemin natif. Aucun
asset propriétaire n'est inclus dans cette note ou dans le dépôt.

## Ressources de l'APK

Lecture de `res/layout/gi_layout_logo.xml` et de `resources.arsc` dans
`~/apks/iav-orig-resign.apk` :

- le `LinearLayout` référence `@color/gi_gameloft_logo_background_color` ; le
  `FrameLayout` référence `@drawable/logo_background_color` ;
- l'`ImageView` a `src=@drawable/data_downloader_spash_logo` (ID
  `0x7f080153`) et `scaleType=6` (`CENTER_CROP`) ;
- l'APK déclare séparément `@drawable/gameloft_logo` (ID `0x7f08018d`). Le
  balayage des références des XML sous `res/` ne trouve pas ce drawable dans
  un `src` de layout. Cela ne permet pas de conclure sur les usages natifs,
  JNI ou par code Java.

`res/drawable/logo_background_color.xml` déclare un `shape` rectangulaire et
un gradient `angle=90`, `startColor=#04bffb`, `endColor=#038ffa`. Le client
historique interprète cet angle du bas vers le haut et dessine le PNG en
`CENTER_CROP`.

**Écart de source à conserver ouvert :** le relais précédent demandait de
prouver que `data_downloader_spash_logo` n'appartient pas à
`gi_layout_logo.xml`. L'AXML établit le contraire : ce layout l'utilise avec le
dégradé bleu. Le rendu modifié sépare néanmoins les fichiers selon le retour
du propriétaire et la consigne de ce lot : `gameloft_logo.png` pour la première
phase et `data_downloader_spash_logo.png` pour la phase studios. Cette
association visuelle demandée ne doit pas être présentée comme l'association
prouvée par `gi_layout_logo.xml`.

## Délais et ordre

Le DEX contient les références `Handler.postDelayed`,
`sendEmptyMessageDelayed`, `sendMessageDelayed` et `View.postDelayed`. Le
balayage des call sites de `classes2.dex` rattache les appels `postDelayed`
trouvés dans les classes Gameloft à `LowProfileListener.ActivateImmersiveMode`,
aux publicités ou à la WebView; il n'en établit aucun pour le splash. Les
chaînes `showLoadingScreen` et `slideshow` ne fournissent pas, à elles seules,
de délai. Aucun temps natif d'affichage des logos ou de la page studios n'est
donc établi. Cette recherche statique ne couvre pas les appels indirects,
réflexifs ou natifs.

Le minimum Linux retenu est de **1 000 ms par phase visible** (Gameloft,
studios et chargement), choix de lisibilité exigé pour cet essai, durée native
inconnue. La progression atteint 100 % selon le modèle Linux existant après
200 ms, puis l'écran de chargement reste affiché jusqu'à son minimum d'une
seconde. Le plafond natif de delta dans `FUN_00492a4c` n'établit pas une durée
de fin d'écran.

## Implémentation et vérification

- `reborn-import --splash` extrait le PNG Gameloft sous
  `splash/gameloft_logo.png` et conserve le PNG downloader sous
  `splash/logo.png` ; les neuf entrées de `LOADING_ASSETS` n'ont pas changé.
- Le client rend le logo Gameloft avec le dégradé extrait et le `CENTER_CROP`
  historique, puis affiche l'image studios entière, centrée sur blanc, sans
  texte ni bouton, à la taille déjà observée (50 % de la hauteur d'écran).
- La machine déterministe couvre Gameloft → studios → chargement ≥ 100 % → P55,
  avec un minimum d'une seconde pour chaque phase initiale.
- `cargo test --locked -p reborn-app` : 120 tests réussis.
- `cargo test --locked -p reborn-import` : 8 tests unitaires et 5 tests
  d'intégration réussis.
- `./dev check` : code de sortie 0; build et Clippy réussis, 367 tests Rust
  réussis (2 ignorés) et 85 tests Python, `OK`.
- L'import sur `/var/tmp/reborn-p55.qVWSpREh` réussit. Les deux logos et les
  neuf ressources de chargement du cache correspondent octet pour octet aux
  membres APK. Aucun asset n'a été ajouté au dépôt.
- Aucune capture ni comparaison visuelle n'a été effectuée, conformément à la
  consigne; le propriétaire juge le rendu.

## Inconnues à transmettre

- **U014** : association native de `gameloft_logo.png` au premier écran et
  résolution de la contradiction entre le parcours observé et le
  `src=data_downloader_spash_logo` de `gi_layout_logo.xml`.
- **U026** : conserver la fermeture native du logo sans durée fixe; documenter
  séparément le minimum Linux de 1 000 ms par phase comme choix de lisibilité,
  durée native inconnue.
- **U028** : conserver ouvert le trajet natif jusqu'à P55. L'ordre des quatre
  phases décrit ici est seulement l'observation du propriétaire.

## Sources

- APK privé : `res/layout/gi_layout_logo.xml`,
  `res/drawable/logo_background_color.xml`, `resources.arsc`, `classes2.dex`.
- Ancien rendu et extraction : `git show 15c83ea --` sur
  `crates/reborn-app/src/main.rs` et `crates/reborn-import/src/main.rs`.
- Code natif : `FUN_00492a4c`, `FUN_004a5bb0`, `FUN_005f4b2c` ;
  `research/76-demarrage.md` §§2.11–2.12 ; `UNKNOWNS.md` U014, U026, U028.