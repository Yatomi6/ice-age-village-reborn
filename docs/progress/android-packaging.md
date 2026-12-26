# P2 — Préparation du portage Android

- **Base** : `13a1dc0` (`agent/android-packaging`)
- **Périmètre** : `packaging/android/`, `docs/android.md`,
  `docs/progress/android-packaging.md`
- **Résultat** : durcissement du script de build (résolution depuis n'importe
  quel répertoire, validation des outils SDK/NDK, mode `--dry-run`, sortie APK
  hors dépôt) ; manifeste clarifié et tâche Gradle ancrée à la racine du dépôt.
  Documentation du setup, de la sonde, de la signature debug et du flux local
  d'extraction d'un APK possédé par l'utilisateur.
- **Vérifications** : `bash -n packaging/android/build.sh`, `--help`,
  `--dry-run` (depuis le dépôt et `/tmp`), rejet d'option inconnue, parsing XML,
  `git diff --check`, `./dev agent check`, `./dev android` et `./dev deps`.
- **Audit** : `./dev audit` échoue sur l'alerte préexistante RUSTSEC-2025-0035
  (`macroquad` 0.4.16, aucun correctif disponible) ; licences et sources passent.
  `./dev deps` signale `proc-macro2` 1.0.108 → 1.0.109 en simulation ; le
  lockfile n'est pas modifié.
- **Limites** : Gradle n'est pas installé, donc le wrapper Gradle n'a pas été
  lancé. L'APK reste une sonde JNI ARM64 ; aucun client Android, cache Android
  intégré ou importateur complet n'est livré. La signature release et les
  hôtes autres que Linux x86_64 ne sont pas configurés.
