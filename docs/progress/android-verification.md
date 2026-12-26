# P6 — Vérification Android

## Résultat

Ajout d'un smoke test ADB au flux `packaging/android/build.sh --verify`.
Le vérificateur statique déjà présent contrôle l'alignement, la signature,
le package, l'activité lanceuse, les entrées ZIP, les descripteurs DEX,
l'architecture des bibliothèques natives et les exports JNI. Le nouveau
`device-test.sh` tente l'installation et le démarrage du Launcher uniquement
si un appareil est en ligne. Il conserve un rapport et le journal d'erreurs
sous `$HOME/iav-build/android/verification` (ou
`REBORN_ANDROID_REPORT_DIR`), jamais dans le dépôt.

## Commandes et résultats

- `./dev agent status` : branche `agent/android-verification`.
- `./dev agent conflicts --mine` : bloqué par un worktree historique manquant
  (`/tmp/tmp.Tty20q1ZLz/test`) ; les chemins communs imprimés n'incluent pas
  les fichiers autorisés de cette tâche.
- `bash packaging/android/build.sh --verify` : réussi sur
  `~/iav-build/android/reborn-arm64.apk` (signature V2/V3, package/activité,
  entrées APK, DEX, ELF AArch64 et exports JNI). Smoke test ignoré car aucun
  appareil en ligne. Rapport :
  `~/iav-build/android/verification/android-verification-20261226T193644Z-3158895.txt`.
- `./dev agent check` : réussi ; build, tests, Clippy et 52 tests Python. Des
  avertissements Clippy préexistants subsistent.
- `bash -n packaging/android/build.sh packaging/android/device-test.sh` et
  `git diff --check` : réussis.

## Limites

Lors de l'inspection, `adb devices -l` ne montrait qu'un transport
`192.168.240.2:5555` à l'état `offline`, donc aucune installation ou exécution
Android réelle n'est disponible dans cet environnement. Le script rapporte ce
cas comme smoke test ignoré et conserve tout de même la réussite statique. Le
smoke test sur appareil ne couvre que le démarrage du Launcher pendant cinq
secondes ; l'import d'un APK, le rendu du jeu, les interactions tactiles et
l'audio nécessitent une validation manuelle sur matériel.
