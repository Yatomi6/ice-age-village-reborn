# Android

## État du portage

`packaging/android/` contient une APK-sonde ARM64 minimale pour vérifier la
chaîne Rust/JNI/Android. Elle affiche la valeur renvoyée par une petite
bibliothèque Rust ; elle **n'est pas le jeu**, n'embarque aucun asset original
et ne charge pas encore le cache local. Le client Android et l'importateur
complet restent à développer.

## Prérequis et build

Le build est prévu sur Linux x86_64. Il requiert :

- JDK 17 ou supérieur (`java`, `javac`, `keytool`) et `zip` ;
- Rust stable via rustup, avec la cible `aarch64-linux-android` ;
- Android SDK en `ANDROID_HOME` ou `ANDROID_SDK_ROOT` (à défaut
  `~/android-sdk`), avec Platform 33, Build Tools 34.0.0 et NDK 27.2.12479018 ;
- `sdkmanager` installé sous `cmdline-tools/latest/bin/` pour le setup.

Après installation du JDK et des outils en ligne de commande du SDK, accepter
les licences Android puis lancer :

```sh
./dev setup android
./dev android
```

Le premier installe la cible Rust et les composants SDK épinglés. Pour vérifier
le plan du script sans SDK ni écriture de fichiers :

```sh
bash packaging/android/build.sh --dry-run
```

Le build valide les exécutables SDK/NDK nécessaires, vérifie `reborn-core` pour
ARM64, compile la sonde JNI et crée
`~/iav-build/android/reborn-diagnostic-arm64.apk`. Définir
`REBORN_ANDROID_OUT_DIR` pour choisir un autre dossier, toujours hors du dépôt ;
le script refuse une destination dans le worktree.
`gradle -p packaging/android assembleDebug` appelle le même script. Les outils
ciblent le NDK Linux x86_64 ; les autres systèmes hôtes ne sont pas configurés.

## Signature

La sonde est signée en mode debug avec une clé temporaire créée dans le
répertoire de build, puis supprimée. `apksigner verify` valide l'APK produite.
Comme la clé change à chaque build, cette APK ne peut pas servir de mise à jour
en place d'une installation signée précédemment. Aucune signature de
distribution/release n'est configurée. Un futur paquet distribuable devra
utiliser une clé stable conservée hors du dépôt et protégée comme un secret ;
ne jamais commiter keystore, mot de passe ou APK.

## Import local d'un APK possédé par l'utilisateur

L'import se fait sur la machine de développement, pas dans l'APK-sonde. Les
APK, extractions, tables, textes et images sont des données propriétaires :
ne les copier ni dans le dépôt, ni dans `assets/`, ni dans un artefact CI, et
ne pas les téléverser vers un service. Garder l'APK source et les sorties dans
des dossiers privés hors du worktree, par exemple `~/apks/` et
`~/iav-extracted/`.

Exemple de pipeline local, en adaptant le nom du fichier et les chemins à
l'inventaire :

```sh
mkdir -p "$HOME/iav-extracted"
python3 tools/apk_inventory.py "$HOME/apks/ice-age-village.apk" \
  --out "$HOME/iav-extracted/apk-inventory.json"
unzip -q "$HOME/apks/ice-age-village.apk" 'assets/*' \
  -d "$HOME/iav-extracted/source"
python3 tools/aurora_extract.py "$HOME/iav-extracted/source/assets" \
  "$HOME/iav-extracted/decoded"
python3 tools/bsprite_extract.py --input "$HOME/iav-extracted/decoded" \
  --output "$HOME/iav-extracted/textures" \
  --manifest "$HOME/iav-extracted/texture-manifest.json"
python3 tools/lang_extract.py "$HOME/iav-extracted/decoded" \
  "$HOME/iav-extracted/languages" \
  --catalog "$HOME/iav-extracted/language-catalog.json"
```

`apk_inventory.py` inspecte l'archive ZIP et écrit un inventaire structurel ;
il ne décode pas les ressources. Les extracteurs attendent les répertoires et
formats indiqués dans leurs options et leurs scripts. Vérifier d'abord
l'inventaire : si les chunks ne sont pas dans `assets/`, adapter le répertoire
source. Les APK fractionnés, fichiers OBB et téléchargements ultérieurs ne
sont pas automatiquement réunis par ce pipeline.

Ces commandes sont des outils de recherche, pas encore un importateur
reproductible de bout en bout. Aucun `reborn-import` ne construit actuellement
un cache Android complet ; les ressources décodées doivent rester locales.
N'utiliser `tools/cachectl.py` qu'une fois un répertoire de cache local complet
disponible, en choisissant une destination hors du dépôt.
