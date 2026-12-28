# P5 — Application Android ARM64

Branche `agent/android-app`, base `6fc7e6966a48eb740d8c78f7b973fc49ea0572f7`.
Périmètre limité à `packaging/android/**`, `docs/android.md` et cette note.

## Résultat

- `2cff454` prépare deux bibliothèques Rust dans un workspace temporaire
  verrouillé et ajoute le lecteur ZIP Java, la conversion privée et le test
  hôte. Cette préparation permet de conserver les points d’entrée Linux et les
  manifestes Cargo intacts. Le client lit les PNG privés avec le décodeur
  Macroquad. L’import ne requiert pas Python sur le téléphone.
- `3a55ca0` remplace la sonde par le lanceur, le sélecteur local et l’activité
  Miniquad. Le bouton Jouer ouvre directement le village pour éviter l’attente
  d’une touche à l’écran titre. Signature de développement éphémère, sauvegarde
  Android automatique désactivée. Le contrôle porte sur l’APK signé.
- Sortie hors dépôt `~/iav-build/android/reborn-arm64.apk`, SHA-256
  `d03c22d28624eb446d1fc3445616ec4761f4d6adf65e7c0ba8ba8c0dc3235486`.
  L’archive contient seulement manifest, ressources Android, DEX et deux ELF.
  Aucun asset source, cache, profil, secret ou APK ajouté à Git.

## Vérifications réalisées

- `./dev agent status`, `./dev agent conflicts --mine` et vérification de la
  base. Chevauchement historique avec `agent/ecrans-client` sur
  `crates/reborn-app/src/main.rs` dès l’ouverture. Leur ancêtre commun est
  `084f0d623e4d019d66689d12e4c5bbe3dfb14ed6`. La comparaison
  `git diff --exit-code 6fc7e69 HEAD -- crates/reborn-app/src/main.rs`
  confirme que P5 n’a pas touché ce fichier. Le contrôle de remise compare
  les deux branches depuis leur ancêtre et signale ce chemin à l’intégrateur.
- `bash packaging/android/build.sh --dry-run` puis
  `bash tools/agent.sh env bash packaging/android/build.sh` réussis.
  JDK 27 avec `-parameters` pour D8, SDK 33, Build Tools 34.0.0 et
  NDK 27.2.12479018. Avertissements de code CLI inutilisé dans la bibliothèque,
  d’API Java dépréciée et d’accès natif du signataire.
- `bash tools/agent.sh env bash packaging/android/test-import.sh <APK local>`
  réussi sur Linux dans un dossier privé temporaire. 275 textures, 31 tables,
  16 langues, 5 échecs individuels. L’index, la table du village et
  `amz/start.data` ont été trouvés. La conversion reste partielle.
- `bash packaging/android/build.sh --verify` réussi, signatures V2/V3,
  alignement, package, lanceur, DEX, ABI et exports JNI. L’ancienne sonde
  est rejetée.
- `./dev agent check` réussi (`bash tools/check.sh`, build, tests Rust,
  Clippy avec avertissements préexistants, 52 tests Python réussis).
  `./dev deps` terminé sans changement du verrou. `./dev audit` échoue
  sur RUSTSEC-2025-0035, Macroquad 0.4.16, sans correctif disponible.
  Licences et sources acceptées.

## Limites et suite

`adb devices` indique uniquement un appareil hors ligne. Aucune installation,
sélection SAF, exécution JNI sur Android, mesure mémoire/GPU, validation
audio, tactile, sauvegarde ou reprise sur appareil. Les commandes de bureau
restent partiellement inaccessibles au toucher. La signature change à chaque
build. Le prochain essai sur appareil ARM64 doit suivre [le guide](../../android.md)
avec un profil de test. L’intégrateur doit coordonner le chevauchement historique
avant la remise automatique. Aucune fusion ni modification d’un autre worktree.
