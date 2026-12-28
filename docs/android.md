# Android ARM64

Le paquet de développement `org.reborn.app` contient une activité de sélection,
le client Macroquad et un importeur Rust. Il ne contient aucune donnée du jeu.
Il cible Android 8 (API 26) ou ultérieur, ABI `arm64-v8a`, SDK cible 33.
Les contrôles sur Linux couvrent le paquet et la conversion locale. Le lancement
sur appareil reste à valider.

**Étape 0 (28 décembre 2026)** : le client embarqué est la coquille de
diagnostic, sans écran de jeu inventé. Les modes et écrans décrits plus bas
datent de l'ancien client et seront réintroduits après reconstruction sourcée
et validation Linux.

## Construire et vérifier

Sur Linux x86_64, prévoir JDK 17 ou supérieur, Python 3, zip, realpath, Rust
stable via rustup et les outils en ligne de commande du SDK Android. Le script
utilise Platform 33, Build Tools 34.0.0 et NDK 27.2.12479018.

```sh
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/android-sdk}}"
"$sdk/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$sdk" --licenses
./dev setup android
bash packaging/android/build.sh --dry-run
bash tools/agent.sh env bash packaging/android/build.sh
bash packaging/android/build.sh --verify
```

Hors branche agent, utiliser `./dev android` pour construire. Gradle propose
aussi `gradle -p packaging/android assembleDebug`. La sortie par défaut est
`~/iav-build/android/reborn-arm64.apk`. Pour la déplacer, exporter
`REBORN_ANDROID_OUT_DIR` vers un dossier hors dépôt. Le script refuse une
destination dans ce worktree. L’option `--client-build` compile uniquement les
deux bibliothèques sous `$CARGO_TARGET_DIR/aarch64-linux-android/release`
(par défaut dans `target/`).

Le build prépare hors dépôt une copie temporaire des sources Rust et des
manifestes. Il y ajoute deux cibles `cdylib` et leurs points d’entrée au niveau
racine des crates. Cargo utilise le verrou du projet avec `--locked`. Les
classes Java de Miniquad viennent de la même dépendance que le code Rust.
L’option `-parameters` de javac permet à D8 de traiter les classes anonymes
avec le JDK 27 testé. Aucun changement de manifeste Cargo partagé n’est requis.

`--verify [chemin.apk]` vérifie l'alignement ZIP, la signature, le package et
l'activité de lancement, les entrées ZIP autorisées, les descripteurs du DEX
et les exports JNI des deux ELF64 AArch64. Il lance ensuite un smoke test
ADB si un seul appareil ou émulateur est en ligne : installation avec
`adb install -r`, lancement du Launcher et contrôle que son processus survit
cinq secondes. Avec plusieurs appareils, définir `REBORN_ANDROID_DEVICE` ;
sans appareil en ligne (notamment s'il est hors ligne), l'étape est marquée
ignorée et la vérification statique reste complète. Le rapport et le journal
d'erreurs Android sont écrits sous
`${REBORN_ANDROID_REPORT_DIR:-$HOME/iav-build/android/verification}`, hors
dépôt. Le test ne désinstalle pas l'application et n'efface pas ses données ;
un conflit de signature peut faire échouer l'installation. Le smoke test ne
valide pas l'import, le rendu du jeu, le tactile ni l'audio.

Le build vérifie aussi le paquet avant publication. La clé de développement
éphémère est supprimée avec le dossier temporaire. Chaque build a donc une
signature et une empreinte différentes. Une mise à jour en place avec une
autre clé échouera.
**Désinstaller ou effacer les données supprime le cache et les sauvegardes.**
Aucune clé de distribution n’est configurée.

## Build CI

Le workflow GitHub Actions `Android APK` s’exécute sur push, pull request et
déclenchement manuel. Il installe les dépendances hôte, JDK 27, Rust stable et
la cible `aarch64-linux-android`, puis prépare Platform 33, Build Tools 34.0.0
et NDK 27.2.12479018. `./dev check` vérifie le workspace avant
`./dev android`, qui compile et vérifie l’APK signé.

Le build ne télécharge ni ne consulte de cache local, APK source, secret ou
asset de jeu. La vérification de paquet n’autorise que le manifeste, les
ressources Android compilées, le DEX et les deux bibliothèques ARM64 attendues ;
elle rejette les entrées supplémentaires. Seul l’APK vérifié est publié comme
artefact `android-arm64-apk` pour sept jours. La clé de développement est
éphémère et n’est pas publiée. Sans appareil ADB, le test d’installation est
ignoré ; la validation d’exécution sur appareil reste à faire.

## Importer puis jouer

Sur un appareil de test ARM64 avec ADB autorisé, installer le paquet et
ouvrir le lanceur.

```sh
adb install "${REBORN_ANDROID_OUT_DIR:-$HOME/iav-build/android}/reborn-arm64.apk"
adb shell am start -n org.reborn.app/.Launcher
```

1. Placer un APK complet possédé localement sur l’appareil. Appuyer sur
   **Choisir mon APK** et sélectionner le document local. Aucune permission de
   stockage globale ou d’accès réseau n’est demandée.
2. Garder l’application ouverte pendant la conversion. Un thread dédié copie
   le document dans le stockage interne. Java vérifie les CRC et ne transmet
   que les groupes numériques et `assets/iav_data.amz`. Aucun code de l’APK
   sélectionné n’est chargé. Les plafonds sont de 1 Gio pour le document,
   512 Mio pour les entrées sélectionnées décompressées et 128 Mio par groupe
   reconstitué. Prévoir aussi de la place pour les fichiers convertis.
3. Rust réutilise le regroupement, les lecteurs AuroraX et AMZ et la conversion
   stricte de `reborn-import`. Les groupes bruts 0 et 999 sont ignorés.
   Le dossier temporaire est renommé en `files/iav-cache` après création de
   l’index et contrôle des textures, de `tables/21_001.bin` et de
   `amz/start.data`. Des conversions individuelles peuvent échouer. Une
   erreur avant publication permet une nouvelle sélection. Après interruption,
   le lanceur nettoie les fichiers temporaires et l’import repart du début.
4. Appuyer sur **Jouer**. Le client démarre dans le processus privé
   `:game` en paysage. `HOME` pointe sur `getFilesDir()`, les PNG sont lus
   directement depuis le système de fichiers et `REBORN_EXTRACTED` désigne
   les blobs privés. Les sauvegardes du client sont séparées sous
   `files/iav-save`. Le mode village (`REBORN_MODE=2`) évite l’écran titre
   qui attend un clavier. Les lancements suivants réutilisent le cache.

Utiliser uniquement un APK de confiance. La sélection ne valide pas l’identité
du fournisseur. Aucun remplacement de cache existant, assemblage de splits,
OBB, DLC ou conversion audio WAV n’est prévu. Les raccourcis clavier, le zoom
à la molette et le déplacement au bouton droit restent des commandes de bureau.

## Test sur hôte et validation matérielle

```sh
bash tools/agent.sh env bash packaging/android/test-import.sh /chemin/prive/source.apk
```

Ce test exécute le même lecteur ZIP Java et la fonction Rust de conversion
sur Linux, dans un répertoire temporaire privé supprimé à la fin. Il ne passe
pas par le fournisseur de documents Android ni JNI. Les sorties et APK sources
doivent rester hors Git. Voir aussi [l’import CLI](import.md).

Sur appareil, vérifier encore l’annulation du sélecteur, le rejet d’un mauvais
fichier, la reprise après interruption, le premier rendu et les interactions
tactiles, puis le retour après mise en veille et la persistance après relance.
Mesurer la mémoire pendant l’import et le chargement de toutes les textures,
l’espace libre, le temps de démarrage et le comportement audio. Aucun de ces
résultats matériels n’est déduit de la vérification statique.

### Dernière tentative sur appareil — 2026-12-26

`bash packaging/android/build.sh --verify` a validé l’APK ARM64
`~/iav-build/android/reborn-arm64.apk` (SHA-256
`d03c22d28624eb446d1fc3445616ec4761f4d6adf65e7c0ba8ba8c0dc3235486`).
Nouvel essai à 20:18 UTC : la vérification statique a réussi et le script
`device-test.sh` a été exécuté à la fois par `--verify` et directement. Les
deux tentatives ont ignoré le smoke test : `adb devices -l` ne montrait que
`192.168.240.2:5555` à l’état `offline`. Rapports :
`~/iav-build/android/verification/android-verification-20261226T201821Z-3490646.txt`
et `~/iav-build/android/verification/android-verification-20261226T201829Z-3491377.txt`.
Leurs journaux logcat correspondants sont restés hors dépôt dans le même
dossier.

Aucune installation, import Android, ouverture du village ou collecte de logs
depuis l’application n’a donc été possible. Pour reprendre le test réel, il
faut démarrer un émulateur ARM64 ou connecter un appareil ARM64 sous Android
8/API 26 ou ultérieur, activer le débogage, autoriser l’hôte ADB, puis vérifier
que `adb devices -l` affiche son numéro de série avec l’état `device` (pas
`offline`). Avec plusieurs appareils, définir `REBORN_ANDROID_DEVICE` sur le
numéro choisi. Un APK complet possédé, accessible au sélecteur de documents,
est nécessaire pour valider l’import interactif. Relancer ensuite
`bash packaging/android/build.sh --verify` : ce smoke test installe l’APK,
lance le Launcher et vérifie que le processus reste actif cinq secondes.
L’import du cache depuis l’APK possédé et l’affichage du village restent des
étapes interactives décrites ci-dessus ; le smoke test ne les automatise pas.
Le résultat détaillé est dans
[`docs/progress/android-reel.md`](archive/progress/android-reel.md).
