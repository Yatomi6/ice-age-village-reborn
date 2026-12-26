# P3 — Build Android

- **Base** : `63cb4d9777ef91f47dee77762220f9538e20097e` sur
  `agent/build-android`, worktree dédié.
- **Périmètre** : `packaging/android/build.sh`, `docs/android.md` et cette note.
- **Résultat** : build ARM64 reproductible de l'APK-sonde, vérification
  indépendante de l'APK signé (alignement, signature, package, DEX, ELF64
  AArch64) et instructions pour importer un APK local vers un cache temporaire.
  Le script refuse maintenant les dossiers de sortie dans le dépôt avant de
  créer le dossier.
- **Import réel** : l'importeur a lu un APK local depuis `~/apks/` et créé un
  cache temporaire hors dépôt. La commande a terminé avec le code 0 et produit
  un index ; le résumé rapportait 149 textures, 31 tables, 16 fichiers LANG et
  131 entrées en échec de conversion. Ce test confirme l'accès et le traitement
  des données locales, mais pas une conversion complète de tous les formats.
- **Commandes exécutées** :
  - `bash -n packaging/android/build.sh`
  - `bash packaging/android/build.sh --dry-run`
  - `bash tools/agent.sh env bash packaging/android/build.sh`
  - `bash packaging/android/build.sh --verify` : signature, alignement,
    manifest, DEX et ELF64 ARM64 vérifiés.
  - vérification négative de `--verify` sur un faux APK temporaire : rejeté.
  - tentative de sortie de build dans le worktree : refusée avant création.
  - `bash tools/agent.sh env cargo run --locked -p reborn-import -- <APK local> <cache temporaire>`
  - `bash tools/agent.sh env cargo test --locked -p reborn-import` : 4 tests
    réussis.
  - `./dev agent check` : réussi, y compris 44 tests Python d'infrastructure.
- **Avertissements** : le contrôle complet passe mais signale les avertissements
  Cargo existants sur `workspace.package.authors` et Clippy dans `reborn-app`.
- **Prérequis constatés** : Linux x86_64, JDK 27, cible Rust
  `aarch64-linux-android`, SDK Platform 33, Build Tools 34.0.0 et NDK
  27.2.12479018 présents sous `~/android-sdk`.
- **Limites** : l'APK généré reste une sonde JNI de diagnostic, non le jeu et
  sans assets. Signature debug éphémère uniquement ; pas de signature release,
  d'installation/exécution sur appareil, ni d'intégration du cache dans le
  client Android. L'import réel a signalé des échecs de conversion à traiter
  dans les travaux de formats/import, hors de ce périmètre.
