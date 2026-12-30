# Relais — chargement-images-2

## Livré

- `reborn-import --splash <APK> [cache]` copie maintenant les PNG de
  `loading_bg` et du slideshow, les variantes de fond réellement référencées
  par `loadingbg.xml`, ainsi que les deux ressources AXML, dans
  `cache/splash/loading/`.
- Ressource d'APK absente/illisible : le message nomme son chemin. Cache splash
  absent/illisible côté client : le journal donne la commande d'extraction.
- Les assets sont conservés dans le cache local uniquement ; aucun PNG/XML
  propriétaire n'est ajouté au dépôt.

## Preuves et limites

- Layout Android : plein écran, vertical, ancré au bas-centre ; barre de
  **200 dp**, hauteur `wrap_content`, `max=100`, marge basse **16 dp**.
  `progress_bar_blue.xml` source fond blanc, bleu `#29acff`, bordure
  `#2395d1` (**1 dp**) et coins **2 dp**. Le fond déclaré est
  `data_downloader_background`, pas `loading_bg.png`.
- `FUN_00492a4c` ramène le delta négatif à 0, plafonne à **200** la valeur
  accumulée dans `UI+0xcd0` et garde le delta brut dans `UI+0xcc4`. La recherche
  du champ dans le dump ne trouve aucune conversion `0..100` ; aucune animation
  de barre n'est fabriquée.
- P=1 documente `30_003` frame 0 et l'astuce autour de `y=H-40`; le corps de
  `FUN_00561ab0` manque au dump. L'image 4 du slideshow n'est pas affichée : son
  rattachement à un écran de boot n'est pas établi.
- **États originaux établis** pour langue supportée/hors ligne :
  `1 → 2 → 3 → 4 → 5 → 3 → 7` (boot, langue, `SYSTEM`, vérification,
  chargement gameplay, village). **P55 après le village n'est pas prouvé**
  (U028). Le mode développeur courant présente logo puis P55 directement ; ce
  n'est pas revendiqué comme ordre original.

`research/161-chargement-images-2.md` contient les détails et sources. U014,
U024 et U028 restent ouverts ; ce lot n'est pas une validation visuelle du
propriétaire, aucune capture originale n'ayant été utilisée.

## Vérifications

- `cargo test --locked -p reborn-import` : **10 réussis** (5 unitaires et 5
  d'intégration), dont le refus d'un cache situé sous Git.
- `cargo test --locked -p reborn-app` : **112 réussis** ; après ajout de
  l'assertion cache absent, `cargo test --locked -p reborn-app shell_tests::missing_cache_counts_zero`
  réussit aussi.
- `reborn-import --splash ~/apks/iav-orig-resign.apk <cache-temporaire>` puis
  comparaison avec les entrées APK : **9 ressources identiques octet pour
  octet** ; le cache temporaire a été supprimé.
- `git diff --check` : réussi. Le contrôle de formatage global signale des
  écarts préexistants dans plusieurs fichiers non modifiés et deux lignes
  existantes de `reborn-import/src/main.rs`; aucun formatage massif n'a été
  appliqué.
- `./dev check` : **réussi (code 0)** ; 85 tests Python réussis, build et
  Clippy terminés avec des avertissements non bloquants.