# Android

## État du portage

`packaging/android/` contient une APK-sonde ARM64 minimale pour vérifier la
chaîne Rust/JNI/Android. Elle affiche la valeur renvoyée par une petite
bibliothèque Rust ; elle **n'est pas le jeu**, n'embarque aucun asset original
et ne charge pas encore le cache local. Le client Android et l'importateur
complet restent à développer.

Le binaire `reborn-app` se compile pour `aarch64-linux-android`, mais son
attribut `macroquad::main` produit actuellement un exécutable Android, pas la
bibliothèque native et l'activité nécessaires à l'APK. `reborn-import` est un
outil CLI hôte ; l'activité Java de la sonde n'offre ni sélection d'APK ni
import vers le stockage privé Android. La commande
`bash tools/agent.sh env bash packaging/android/build.sh --client-build`
reproduit les vérifications et le cross-build du binaire avec le linker NDK.
Elle ne construit pas l'APK du jeu. Tant que le point d'entrée Android et le
flux d'import vers le cache privé ne sont pas intégrés, seule l'APK-sonde peut
être empaquetée et vérifiée par le script ci-dessous.

## Prérequis et build

Le build est testé et prévu sur Linux x86_64. Il requiert :

- JDK 17 ou supérieur (`java`, `javac`, `keytool`), `zip`, `realpath` et
  Python 3 (vérification de l'APK) ;
- Rust stable via rustup, `cargo` et la cible `aarch64-linux-android` ;
- Android SDK en `ANDROID_HOME` ou `ANDROID_SDK_ROOT` (à défaut
  `~/android-sdk`), avec Platform 33, Build Tools 34.0.0 et NDK 27.2.12479018 ;
- `sdkmanager` installé sous `cmdline-tools/latest/bin/` pour le setup.

Après installation du JDK et des outils en ligne de commande du SDK, accepter
les licences Android, puis installer les composants et compiler :

```sh
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}"
"$sdk/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$sdk" --licenses
./dev setup android
./dev android
```

`./dev setup android` installe la cible Rust et les composants SDK épinglés.
Le build vérifie aussi `reborn-core` pour ARM64, compile la sonde JNI et crée
`~/iav-build/android/reborn-diagnostic-arm64.apk`. Définir
`REBORN_ANDROID_OUT_DIR` pour choisir un autre dossier, toujours hors du dépôt ;
le script refuse une destination dans le worktree.

Pour afficher le plan sans compiler, ou vérifier un APK produit :

```sh
bash packaging/android/build.sh --dry-run
bash packaging/android/build.sh --verify
bash packaging/android/build.sh --verify /chemin/hors-du-depot/diagnostic.apk
```

`--dry-run` ne contrôle pas les prérequis. `--verify` vérifie l'alignement ZIP,
la signature Android, le package attendu, les entrées DEX/manifest et que la
bibliothèque native de l'APK-sonde est un ELF64 ARM64 valide. Sans argument
APK, il vérifie celui du dossier de sortie configuré. Ce contrôle ne prouve
pas que le jeu ni l'import de cache sont présents. `./dev android --verify`
transmet cette option au script. `gradle -p packaging/android assembleDebug`
appelle le build de la sonde.
Les outils NDK ciblent Linux x86_64 ; les autres systèmes hôtes ne sont pas
configurés.

Pour contrôler et compiler seulement le client Rust ARM64, sans produire
d'APK :

```sh
bash tools/agent.sh env bash packaging/android/build.sh --client-build
```

La commande configure explicitement
`aarch64-linux-android26-clang` comme linker puis lance `cargo check` et
`cargo build` pour `reborn-app`. Le binaire généré dans le `target` isolé du
profil agent n'est pas une bibliothèque JNI ni un paquet installable. Ne pas
confondre cette étape avec `./dev android`, qui génère l'APK-sonde.

## Signature

La sonde est signée en mode debug avec une clé temporaire créée dans le
répertoire de build, puis supprimée. `apksigner verify` valide l'APK produite.
Comme la clé change à chaque build, cette APK ne peut pas servir de mise à jour
en place d'une installation signée précédemment. Aucune signature de
distribution/release n'est configurée. Un futur paquet distribuable devra
utiliser une clé stable conservée hors du dépôt et protégée comme un secret ;
ne jamais commiter keystore, mot de passe ou APK.

## Import local d'un APK possédé par l'utilisateur

L'importeur se teste sur la machine de développement, pas dans l'APK-sonde.
Avec un APK possédé localement, le test de bout en bout lit directement son ZIP
et importe ses ressources dans un cache temporaire hors du dépôt :

```sh
apk="$HOME/apks/ice-age-village.apk"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/reborn-android-import.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
bash tools/agent.sh env cargo run --locked -p reborn-import -- \
  "$apk" "$tmp/cache"
test -s "$tmp/cache/index.json"
```

Le code de sortie indique le succès du pipeline ; la ligne `cache:` compte
également les entrées qui n'ont pas pu être converties. Un code zéro ne signifie
donc pas que tous les formats présents dans toute version d'APK sont pris en
charge. Si aucun APK possédé n'est disponible, `cargo test --locked -p
reborn-import` utilise des APK synthétiques et vérifie les formats et erreurs,
mais ne remplace pas ce test réel.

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

Ces commandes sont des outils de recherche ; `reborn-import` peut produire un
cache local à partir des groupes d'assets qu'il reconnaît, mais ne construit
pas encore un cache Android consommé par l'application. Les APK fractionnés,
fichiers OBB et téléchargements ultérieurs ne sont pas réunis automatiquement.
N'utiliser `tools/cachectl.py` qu'une fois un répertoire de cache local complet
disponible, en choisissant une destination hors du dépôt.
