# P4 — Client Android

- **Branche** : `agent/android-client`.
- **Périmètre** : `packaging/android/build.sh`, `docs/android.md` et cette note.
- **Résultat** : ajouté `--client-build` pour compiler reproductiblement
  `reborn-app` sur ARM64 Android avec le linker NDK épinglé. `cargo check` et
  `cargo build` réussissent avec ce linker. Le résultat est un exécutable Rust,
  pas une bibliothèque JNI ni une APK installable ; l'intégration complète
  reste bloquée et est explicitement distinguée de l'APK-sonde dans la
  documentation.
- **Blocage P4** : l'activité Java existante ne fait qu'appeler la fonction
  native de démonstration. Elle ne sélectionne pas d'APK ni ne remplit le
  cache privé Android. `reborn-import` est un binaire CLI hôte et
  `reborn-app` utilise actuellement son entrée Macroquad sans couche d'activité
  Android ni accès au cache du bac à sable Android. Aucun APK du jeu n'a donc
  été assemblé. La suite nécessite un point d'entrée/activité Android et un
  flux d'import local vers le cache privé, avant le packaging de
  `libreborn-app`.
- **Commandes et vérifications** :
  - `./dev agent status` : worktree `agent/android-client`.
  - `./dev agent conflicts --mine` : aucun chemin partagé en conflit.
  - `bash packaging/android/build.sh --dry-run` : plan de build de la sonde
    correct, sortie hors dépôt sous `~/iav-build/android`.
  - `bash -n packaging/android/build.sh` : réussi.
  - `bash tools/agent.sh env bash packaging/android/build.sh --client-build` :
    réussi (vérification puis build ARM64 Android).
  - `bash tools/agent.sh env cargo check --locked --target aarch64-linux-android -p reborn-app` :
    réussi.
  - `bash tools/agent.sh env cargo build --locked --target aarch64-linux-android -p reborn-app` :
    échec avec le linker hôte `cc` (option Android `-mfix-cortex-a53-843419`
    inconnue).
  - Même `cargo build` précédé de
    `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$HOME/android-sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang"` :
    réussi ; cette configuration est intégrée à `--client-build`.
  - `bash packaging/android/build.sh --verify` : réussi pour
    `~/iav-build/android/reborn-diagnostic-arm64.apk` ; ZIP/alignement,
    signature V2/V3, package, DEX et ELF64 AArch64 valides.
    SHA-256 constaté : `814c8ca7898afcf013699a02b17f984fd08c33c60854b0d48daaf935c649c850`.
  - `./dev deps && ./dev audit` : contrôle dépendances/licences terminé,
    audit en échec sur l'avis existant `RUSTSEC-2025-0035` de `macroquad
    0.4.16` (soundness, aucune version corrigée disponible). Aucun manifeste
    ni lockfile modifié.
  - `./dev agent check` : réussi, y compris 44 tests Python
    d'infrastructure ; avertissements Clippy préexistants dans `reborn-app`.
- **Données et limites** : aucun APK source, asset, cache, sauvegarde ou secret
  propriétaire utilisé ou ajouté au dépôt. L'APK vérifiée est uniquement la
  sonde de diagnostic ; aucune installation sur appareil ni validation du
  client/cache Android n'a été faite.
