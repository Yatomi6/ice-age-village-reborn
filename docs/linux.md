# Linux — installation et lancement sur une nouvelle machine

Ce guide décrit le parcours complet : récupérer le dépôt, compiler le client,
importer ses assets depuis un APK Ice Age Village que l'on possède, puis lancer
le jeu. Aucun asset propriétaire n'est fourni par le dépôt : le client charge
un cache local créé par l'utilisateur, hors du dépôt Git.

## Prérequis

- Linux x86_64 avec affichage (X11 ou Wayland via XWayland) et OpenGL.
- Git, Bash, Python 3.10+, un compilateur C, curl et les outils GNU.
- Rust stable récent (1.89 ou plus) via rustup ou mise.
- Bibliothèques système : ALSA, X11, Xi, OpenGL et les bibliothèques X
  utilisées par le client (Xrandr, Xcursor).
- `ffmpeg` uniquement pour décoder les sons `.mpc` en WAV lors de l'import.
- Pour les paquets : `base-devel` (dont `makepkg`) sur Arch pour le mode
  `arch`. L'AppImage utilise `curl` et `sha256sum` pour télécharger et vérifier
  les outils AppImage.

Installation des paquets système :

```sh
# Arch Linux
sudo pacman -S --needed base-devel git python rust alsa-lib libx11 libxi \
  libxrandr libxcursor libglvnd gcc-libs ffmpeg

# Ubuntu / Debian
sudo apt-get install -y build-essential git python3 rustc cargo \
  libasound2-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev \
  libgl1-mesa-dev ffmpeg
```

Le script `./dev setup` installe Rust stable, rustfmt et Clippy via rustup puis
télécharge les dépendances verrouillées. `./dev doctor` vérifie les outils et
les bibliothèques.

## 1. Récupérer le dépôt

Le dépôt est public depuis le 26 décembre 2026 :

```sh
git clone <url-du-depot> ice-age-village-reborn
cd ice-age-village-reborn
./dev setup        # ou : rustup toolchain install stable && cargo fetch --locked
./dev doctor
```

Ne jamais copier d'APK, d'assets extraits ou de sauvegardes dans ce dossier.
Utiliser des répertoires privés hors du worktree, par exemple `~/apks/`,
`~/iav-extracted/`, `~/iav-cache/` et `~/iav-save/`.

## 2. Compiler le client

```sh
./dev build                    # cargo build --workspace --locked
cargo build --release --locked -p reborn-app
```

Le binaire est `target/release/reborn-app`. `reborn-import` n'est nécessaire
que pour créer ou reconstruire le cache local.

## 3. Importer ses assets depuis son APK possédé

Le pipeline actuel est reproductible mais manuel. L'import automatique complet
est en cours dans la tâche I2 ; en attendant, suivre les étapes ci-dessous.
Adapter `APK`, `EXTRACTED` et `CACHE` à ses propres chemins.

```sh
APK="$HOME/apks/ice-age-village.apk"
EXTRACTED="$HOME/iav-extracted"
CACHE="$HOME/iav-cache"

# Inventaire de l'APK (lecture seule, sortie hors dépôt)
python3 tools/apk_inventory.py "$APK" --out "$EXTRACTED/apk-inventory.json"

# Décompresser le contenu de assets/
mkdir -p "$EXTRACTED/source"
unzip -q "$APK" 'assets/*' -d "$EXTRACTED/source"

# Extraire les archives AuroraX (blobs .bin hors dépôt)
python3 tools/aurora_extract.py "$EXTRACTED/source/assets" "$EXTRACTED/blobs"

# Décoder textures, tables, langues et iav_data.amz vers le cache local
cargo run --release --locked -p reborn-import -- \
  "$EXTRACTED/blobs" "$CACHE" "$EXTRACTED/source/assets/iav_data.amz"

# Liste noire de mots (21_010), sons WAV et mapping des glyphes de police
python3 tools/wordlist_extract.py
python3 tools/audio_extract.py "$EXTRACTED/source/assets" "$CACHE"
mkdir -p "$CACHE/fonts"
python3 tools/glyph_mapping.py --cache "$CACHE" --out "$CACHE/fonts/glyph-map.json"
```

Points à vérifier :

- Si l'inventaire montre que les chunks ne sont pas sous `assets/`, adapter le
  répertoire source. Les APK fractionnés, fichiers OBB et téléchargements
  ultérieurs ne sont pas réunis automatiquement.
- `reborn-import` lit les `*.bin` plats du répertoire extrait et attend
  `iav_data.amz` en troisième argument (par défaut
  `~/apks/iav_assets/assets/iav_data.amz`).
- `audio_extract.py` utilise `ffmpeg` ; sans lui, le client démarre sans sons.
- Le client lit la police `1_000.bin` dans le répertoire extrait
  (`REBORN_EXTRACTED`, par défaut `~/iav-extracted`). Chemin à transmettre si
  les blobs sont ailleurs.
- Les textes `.LANG` et toutes les ressources extraites restent dans les
  dossiers privés ci-dessus, jamais dans Git ni dans un artefact partagé.

Contrôle de complétude (chemins par défaut) : `python3 tools/verify_extraction.py`.

## 4. Lancer le client

```sh
./target/release/reborn-app "$CACHE"
```

Sans argument, le client utilise `~/iav-cache`. Au premier lancement, l'écran
d'accueil s'affiche ; `Entrée` ou `Espace` passe dans le village.

Variables utiles :

| Variable | Rôle | Défaut |
|---|---|---|
| `REBORN_SAVE` | Fichier de carte sauvegardé (dossier réservé par le client) | `~/iav-save/IceAgeMap` |
| `REBORN_EXTRACTED` | Blobs extraits lus pour les polices et les sprites | `~/iav-extracted` |
| `REBORN_MODE` | `0` atlas, `1` sprite, `2` village | `2` |
| `REBORN_LOG` | Niveau de journal (`off` à `trace`) | `info` |
| `REBORN_LOG_FILE` | Ajoute un fichier de log dans un dossier existant | aucun |
| `REBORN_MODS` | Manifestes d'extensions visuelles (voir `docs/mod-example.json`) | aucun |

`./dev run [cache]` compile en mode debug, lance le client et isole le profil
pour les branches `agent/*`. Les touches et les diagnostics (F3, F4, F5) sont
décrits dans [docs/infrastructure.md](infrastructure.md).

## 5. Paquets et archives

Le script `packaging/linux/package.sh` construit le binaire release et produit
un livrable dans `dist/` (hors Git) :

```sh
bash packaging/linux/package.sh --dry-run          # plan et prérequis seulement
./dev package                                      # AppImage (défaut)
./dev package arch                                 # paquet Pacman (.pkg.tar.zst)
./dev package tar                                  # archive .tar.gz portable
# équivalents : bash packaging/linux/package.sh [appimage|arch|tar]
```

Tous les modes sont prévus pour Linux x86_64 et fonctionnent depuis n'importe
quel répertoire. Le script refuse une autre architecture.

### AppImage

```sh
chmod +x dist/Reborn-*-x86_64.AppImage
./dist/Reborn-*-x86_64.AppImage "$HOME/iav-cache"
```

Sans FUSE : `APPIMAGE_EXTRACT_AND_RUN=1 ./dist/Reborn-*.AppImage`. Les outils
AppImage sont téléchargés avec vérification SHA-256 par
`tools/infra/bootstrap.sh`. L'AppImage n'est pas signée.

### Paquet Arch (PKGBUILD)

```sh
sudo pacman -U dist/reborn-app-*.pkg.tar.zst
reborn-app "$HOME/iav-cache"
```

Le paquet installe `/usr/bin/reborn-app`, l'entrée de menu
`/usr/share/applications/reborn.desktop` et l'icône
`/usr/share/icons/hicolor/scalable/apps/reborn.svg`. Le `PKGBUILD` est
alimenté avec la version du binaire local et ne télécharge rien. Sans droit
root, utiliser plutôt l'archive `tar`.

### Archive portable (tar.gz)

```sh
tar xzf dist/Reborn-*-x86_64.tar.gz
cd Reborn-*-x86_64
./reborn-app "$HOME/iav-cache"
```

L'archive contient `reborn-app`, `reborn.desktop`, `reborn.svg` et `PKGBUILD`.
Pour une entrée de menu locale, copier le `.desktop` et l'icône dans
`~/.local/share/applications/` et `~/.local/share/icons/hicolor/scalable/apps/`,
avec un chemin absolu dans `Exec=`.

## Limites

- Le client ne fonctionne que sur Linux x86_64 ; la glibc de la machine doit
  être au moins aussi récente que celle du build.
- Le dépôt et les artefacts ne contiennent aucun asset original : sans cache
  local importé depuis un APK possédé, le client n'affiche qu'un écran
  « no textures found ».
- L'import des assets est encore une suite de scripts de recherche, pas un
  importateur unique automatique (tâche I2).
- Les paquets ne sont pas signés et aucune publication automatique de release
  n'est faite. Les livrables CI sont privés et temporaires.
- Le portage Android reste une sonde de diagnostic, voir
  [docs/android.md](android.md).
- Un affichage et OpenGL sont nécessaires ; le client n'est pas conçu pour
  tourner sans écran.
