# Guide du joueur — Ice Age Village: Reborn

Ce guide décrit le parcours utilisateur sous Linux : installer le client,
importer ses assets depuis un APK Ice Age Village que vous possédez, lancer le
jeu, utiliser le clavier et gérer ses sauvegardes.

Le dépôt ne contient **aucun asset** du jeu original (textures, sons, polices,
textes, tables, APK, sauvegardes). Le client charge à l'exécution un cache
local que vous créez vous-même, hors du dépôt Git. Reborn est un projet en
cours de développement : l'état réel des fonctionnalités est tenu à jour dans
[PROGRESS.md](../../PROGRESS.md) et [ROADMAP.md](../../ROADMAP.md). La cible Android
n'est pour l'instant qu'une sonde de diagnostic ([docs/android.md](../android.md)).

## Avant de commencer

- Linux x86_64 avec affichage (X11 ou Wayland via XWayland) et OpenGL. Le
  client n'est pas conçu pour tourner sans écran.
- Git, Bash, Python 3.10+, un compilateur C, `curl` et les outils GNU.
- Rust stable récent (1.89 ou plus) via rustup ou mise.
- Bibliothèques système ALSA, X11, Xi, OpenGL, Xrandr et Xcursor.
- `ffmpeg` uniquement pour décoder les sons `.mpc` en WAV (facultatif : sans
  sons, le client démarre quand même).
- Un APK **Ice Age Village** complet et de confiance que vous possédez, gardé
  hors du dépôt.

Prévoyez des dossiers privés hors de toute arborescence Git, par exemple
`~/apks/`, `~/iav-extracted/`, `~/iav-cache/` et `~/iav-save/`. Ne copiez
jamais d'APK, d'assets extraits ou de sauvegarde dans le worktree.

## 1. Installer les outils et récupérer le dépôt

Paquets système :

```sh
# Arch Linux
sudo pacman -S --needed base-devel git python rust alsa-lib libx11 libxi \
  libxrandr libxcursor libglvnd gcc-libs ffmpeg

# Ubuntu / Debian
sudo apt-get install -y build-essential git python3 rustc cargo \
  libasound2-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev \
  libgl1-mesa-dev ffmpeg
```

Récupérer le dépôt public puis préparer la toolchain :

```sh
git clone https://github.com/Yatomi6/ice-age-village-reborn.git
cd ice-age-village-reborn
./dev setup      # Rust stable, rustfmt, Clippy, dépendances verrouillées
./dev doctor     # vérifie outils, bibliothèques, chemins communs
```

Le détail des commandes de développement est dans
[docs/developpement.md](../developpement.md) et le parcours Linux complet dans
[docs/linux.md](../linux.md).

## 2. Compiler le client

```sh
./dev build                                       # cargo build --workspace --locked
cargo build --release --locked -p reborn-app      # binaire release
```

Le binaire est `target/release/reborn-app`. La crate `reborn-import` ne sert
qu'à créer ou reconstruire le cache local.

### Paquets et archives (facultatif)

```sh
bash packaging/linux/package.sh --dry-run   # plan et prérequis seulement
./dev package                               # AppImage (défaut)
./dev package arch                          # paquet Pacman (.pkg.tar.zst)
./dev package tar                           # archive .tar.gz portable
```

Les livrables sont écrits dans `dist/`, hors Git. L'AppImage n'est pas signée ;
sans FUSE, lancez-la avec `APPIMAGE_EXTRACT_AND_RUN=1`. Le paquet Arch
installe `/usr/bin/reborn-app`, une entrée de menu et une icône. Sans droit
root, préférez l'archive `tar.gz`. Détails et limites :
[docs/linux.md](../linux.md) section « Paquets et archives ».

## 3. Importer ses assets depuis l'APK possédé

### Import automatique (recommandé)

Depuis la racine du projet, avec un chemin de cache absent ou vide :

```sh
cargo run --locked --offline -p reborn-import -- "$HOME/apks/jeu.apk"
```

Le cache par défaut est `~/iav-cache`. Pour un cache séparé :

```sh
cargo run --locked --offline -p reborn-import -- "$HOME/apks/jeu.apk" "$HOME/iav-cache-essai"
```

Points importants :

- Le premier import exige une destination absente ou vide. Le programme
  refuse un cache associé à un autre APK, même avec un nom de fichier
  identique. Pour repartir de zéro, choisissez un nouveau dossier vide.
- La progression s'affiche sur la sortie d'erreur. À la fin, vérifiez le code
  de sortie zéro et le bilan. `index.json` est publié en dernier : attendez la
  fin avant d'ouvrir le jeu.
- Après une interruption, relancez **la même commande** en conservant
  `.import-v1/` et `blobs/` : les groupes manquants ou altérés sont réextraits
  et seuls les fichiers différents sont remplacés.
- Les entrées `failed` de `index.json` signalent des sprites sans texture
  décodable ; c'est attendu pour quelques en-têtes sans pixels (bilan dans
  [research/16-extraction-complete.md](../../research/16-extraction-complete.md)).
- L'importeur ne vérifie pas la signature Android de l'APK et ne limite pas la
  mémoire de décompression : n'utilisez que des fichiers de confiance.
- Ne publiez jamais le cache, ses index ou l'APK, et ne les ajoutez pas à Git.

Référence complète (contenu du cache, reprise, mode dossier, mode de test) :
[docs/import.md](../import.md).

### Compléments non couverts par l'import automatique

L'import APK produit textures, tables, langues et entrées AMZ, mais **pas** les
sons WAV, le mapping des glyphes ni la liste de mots. Pour un client complet,
décompressez le contenu `assets/` de l'APK dans un dossier privé, puis :

```sh
APK="$HOME/apks/ice-age-village.apk"
EXTRACTED="$HOME/iav-extracted"
CACHE="$HOME/iav-cache"

unzip -q "$APK" 'assets/*' -d "$EXTRACTED/source"

# Sons WAV + <cache>/audio/manifest.tsv (nécessite ffmpeg)
python3 tools/audio_extract.py "$EXTRACTED/source/assets" "$CACHE"

# Mapping glyphe -> Unicode pour la police 1_000
mkdir -p "$CACHE/fonts"
python3 tools/glyph_mapping.py --cache "$CACHE" --out "$CACHE/fonts/glyph-map.json"

# Liste de mots (21_010), lue par défaut dans ~/iav-cache/tables
python3 tools/wordlist_extract.py
```

Sans dossier `audio/`, le client démarre silencieusement (aucun son). Les
commandes du pipeline manuel historique (inventaire, extraction AuroraX, mode
dossier de `reborn-import`, contrôle de complétude `tools/verify_extraction.py`)
sont décrites dans [docs/linux.md](../linux.md) section « Importer ses assets
depuis son APK possédé ».

## 4. Lancer le client

```sh
./target/release/reborn-app "$HOME/iav-cache"
```

Sans argument, le client utilise `~/iav-cache`. `./dev run [cache]` compile en
mode debug, lance le client et isole automatiquement le profil pour les
branches `agent/*`.

Au lancement, l'écran d'accueil s'affiche après une courte phase de chargement.
`Entrée` ou `Espace` quitte l'accueil (une première pression écarte le
chargement, la suivante entre dans le village). Si la variable `REBORN_MODE`
est définie, l'accueil est sauté.

Variables d'environnement utiles :

| Variable | Rôle | Défaut |
|---|---|---|
| `REBORN_SAVE` | Fichier de carte sauvegardé ; le client réserve son dossier parent | `~/iav-save/IceAgeMap` |
| `REBORN_EXTRACTED` | Blobs extraits lus pour les polices et les sprites (`1_000.bin`) | `~/iav-extracted` |
| `REBORN_MODE` | `0` atlas, `1` sprite, `2` village | `2` |
| `REBORN_LOG` | Niveau de journal (`off`, `error`, `warn`, `info`, `debug`, `trace`) | `info` |
| `REBORN_LOG_FILE` | Ajoute un fichier de log dans un dossier existant (rotation `.1` à 2 Mo) | aucun |
| `REBORN_MODS` | Manifestes d'extensions visuelles, séparés par `:` (voir [docs/mod-example.json](../mod-example.json)) | aucun |
| `REBORN_DEBUG` | Affiche le HUD de diagnostic dès le départ (équivalent F3) | désactivé |
| `REBORN_NO_AUDIO` | Définie, désactive complètement l'audio | audio actif |
| `REBORN_AUDIO_VOLUME` | Volume maître de 0 à 1 | valeur interne |
| `REBORN_AUDIO_MUTE` | `0` laisse le son, toute autre valeur démarre muet | non muet |
| `REBORN_INDEX` | Atlas affiché au départ en mode 0/1 | `0` |

## 5. Commandes clavier et souris

### Écran d'accueil

| Touche | Action |
|---|---|
| `Entrée` ou `Espace` | Écarte le chargement puis entre dans le village |

### Village (mode 2)

| Commande | Action |
|---|---|
| Clic gauche | Sélectionne un objet et récolte s'il est prêt ; sur une case vide, achète l'objet de boutique choisi |
| Clic droit + glisser | Déplace la vue |
| Molette | Zoom |
| `F` | Bascule entre zoom ajusté à l'écran et échelle native des pixels |
| Flèches | Déplacent le curseur de placement utilisé pour les achats |
| `C` | Récolte tous les objets prêts |
| `X` | Vend l'objet sélectionné |
| `Z` | Range l'objet sélectionné |
| `S` | Sauvegarde la partie (voir section 6) |
| `P` | Ouvre/ferme la boutique (si la table de boutique est chargée) |
| `G` | Ouvre/ferme les quêtes |
| `N` | Ouvre/ferme la nurserie |
| `O` | Ouvre/ferme les collections |
| `K` | Ouvre/ferme les succès |
| `L` | Ouvre/ferme les déblocages |
| `M` | Ouvre/ferme les mini-jeux |
| `Échap` | Ferme le panneau ouvert, sinon désélectionne l'objet |
| `Tab` | Fait défiler les modes d'affichage (atlas, sprite, village) |

### Panneaux du village

| Panneau | Touches |
|---|---|
| Boutique | `Gauche`/`Droite` changent de catégorie (9 onglets), `Haut`/`Bas` changent d'objet, `I` affiche la fiche, `Entrée` achète à la case du curseur, `Échap` ferme |
| Quêtes | `Haut`/`Bas` choisissent une quête, `Entrée` demande son activation (si débloquée), `Échap` ferme |
| Nurserie | `Gauche`/`Droite` choisissent un emplacement, `Entrée` agit sur l'emplacement, `Échap` ferme |
| Collections | `Haut`/`Bas` choisissent une collection, `Entrée` l'ouvre ; sur une collection complète, `Entrée`/`Espace` ferment le popup et `T` journalise l'action de partage |
| Succès, Déblocages | `Échap` ferme |

### Mini-jeux (touche `M`)

Le menu des mini-jeux propose `1` pour Kung Fu Scrat et `2` pour Sid's Egg
Rescue (mode entraînement). En jeu :

| Touche | Action |
|---|---|
| `Espace` | Action principale (lancer la vague, frapper, plonger) |
| `X` | Manquer un coup (Kung Fu Scrat) |
| `Bas` | Descendre d'un niveau de profondeur (Sid's Egg Rescue) |
| `P` | Pause / reprise |
| `Entrée` | Demande les résultats |
| `Échap` ou `M` | Quitte le mini-jeu ou le menu |
| `Espace`, `Entrée` ou `Échap` | Ferme l'écran de résultats |

### Diagnostics et audio

| Touche | Action |
|---|---|
| `F2` | Affiche/masque le HUD de diagnostic du village |
| `F3` | Affiche/masque les temps d'image, objets, caméra et sélection |
| `F4` | Affiche/masque les rectangles et ancrages des sprites |
| `F5` | Recharge les manifestes d'extensions visuelles (`REBORN_MODS`) |
| `F8` | Bascule muet / son |
| `=` / `-` | Augmente / diminue le volume par pas de 0,1 |

## 6. Sauvegardes

Par défaut, la carte est enregistrée dans `~/iav-save/IceAgeMap` (variable
`REBORN_SAVE`). La touche `S` enregistre la carte au format original et les
fichiers associés :

- `IceAgeMap` : carte de village au format original (XTEA).
- `IceAgeMap.reborn.json` : progression locale Reborn (pièces, niveau, XP,
  glands, tâches validées, pièces récoltées par quête). Gardez ce fichier avec
  la carte.
- `IceAgePlayerVO` : profil original, mis à jour s'il existe déjà à côté de la
  carte.

Le client réserve le dossier parent de `REBORN_SAVE` pour la session. À chaque
sauvegarde, il prépare les fichiers dans `.reborn-preparing`, publie
`.reborn-pending`, puis renomme ; au démarrage il valide les CRC et termine les
renommages restants avant lecture. Le dossier `.reborn-backup` conserve la
génération précédente des fichiers remplacés. Si le journal est endommagé, le
client refuse d'ouvrir le profil : conservez d'abord une copie du dossier
complet avant toute intervention.

Utilisez un dossier dédié par profil, sur un système de fichiers Linux local
avec verrouillage et liens physiques. Deux clients ne peuvent pas partager le
même dossier de sauvegarde. La procédure de retour arrière sur une copie est
décrite dans [docs/infrastructure.md](../infrastructure.md) section
« Sauvegardes » ; ne modifiez jamais les fichiers de secours en place. Le
format de la progression locale est documenté dans
[research/15-local-progress.md](../../research/15-local-progress.md).

## 7. Dépannage

**« no textures found » au lancement.** Le cache est vide ou le chemin passé en
argument est incorrect : vérifiez que `<cache>/textures` contient des PNG, ou
relancez l'import dans un dossier vide. `Échap` ferme cet écran.

**Aucun son.** `ffmpeg` manquant ou étape `tools/audio_extract.py` non
exécutée : vérifiez la présence de `<cache>/audio/manifest.tsv` et des WAV. Le
client démarre silencieusement sans ce dossier. Vérifiez aussi `REBORN_NO_AUDIO`,
`REBORN_AUDIO_MUTE`, la touche `F8` et le volume système.

**Textes ou glyphes incomplets.** Générez `<cache>/fonts/glyph-map.json` avec
`tools/glyph_mapping.py` et vérifiez que `cache/lang/` contient les fichiers de
langue (`22.pak_001.bin` pour le français, `22.pak_000.bin` pour l'anglais).
Certains libellés n'ont pas encore de traduction décodée et retombent sur un
texte par défaut.

**Import interrompu ou en erreur.** Relancez la même commande sans supprimer
`.import-v1/` ni `blobs/`. Vérifiez l'espace disque, les permissions et la
présence des groupes 21, 22 et d'`assets/iav_data.amz`. Pour repartir de zéro,
choisissez un nouveau dossier vide.

**Le client refuse d'ouvrir le profil de sauvegarde.** Un autre client utilise
peut-être le même dossier, ou le journal `.reborn-pending/journal.json` est
endommagé. Fermez les autres instances, copiez le dossier complet, inspectez la
transaction et utilisez un dossier distinct par profil via `REBORN_SAVE`.

**Affichage noir ou fenêtre absente.** Le client exige un affichage X11 ou
Wayland (XWayland) et OpenGL ; il ne tourne pas sans écran. Vérifiez aussi que
la glibc de la machine est au moins aussi récente que celle du binaire.

**Erreur de lancement d'un paquet.** Rétablissez le droit d'exécution avec
`chmod +x reborn-app` après téléchargement d'un livrable, ou utilisez
l'archive `tar.gz` en mode portable.

**Diagnostiquer plus finement.** `REBORN_LOG=debug` augmente la verbosité (les
journaux peuvent contenir des chemins locaux : gardez-les privés),
`REBORN_LOG_FILE` les écrit dans un fichier, `F3`/`F4` affichent les
diagnostics à l'écran. `./dev run` produit en cas de sortie non nulle un rapport
local `dist/crash-*.log`. Les touches et variables de diagnostic sont décrites
dans [docs/infrastructure.md](../infrastructure.md).

## Limites connues

- Linux x86_64 uniquement ; Android n'est qu'une sonde de diagnostic
  ([docs/android.md](../android.md)).
- Sans cache local importé depuis un APK possédé, le client n'affiche que
  l'écran « no textures found ».
- L'import APK ne convertit ni les sons ni le mapping des glyphes : les étapes
  complémentaires de la section 3 restent nécessaires pour un client complet.
- Les paquets ne sont pas signés et aucune release publique automatique n'est
  publiée.
- Les écrans et comportements ne sont pas encore tous comparés pixel par pixel
  à l'original ; le détail par domaine est dans [PROGRESS.md](../../PROGRESS.md).
- Le multijoueur en ligne (amis, visites, classements) est reporté.
- La propriété intellectuelle d'*Ice Age Village* appartient à ses ayants
  droit ; ce projet est un travail de recherche et de préservation non
  affilié à Gameloft et ne fournit aucun contenu original.
