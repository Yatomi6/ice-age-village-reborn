# P7 — Test Android réel

Branche `agent/android-reel`. Périmètre limité à `packaging/android/**`,
`docs/android.md` et cette note. Aucun changement de script n’était nécessaire :
la vérification APK appelle déjà le smoke test ADB, qui gère explicitement
l’absence d’appareil en ligne.

## Résultat

La vérification statique de l’APK a réussi. Le test d’exécution a été ignoré,
car `adb devices -l` ne voyait que `192.168.240.2:5555` à l’état `offline`.
Il n’y a donc eu ni installation, ni lancement Android, ni import du cache
privé, ni affichage du village. Le script est prêt à être relancé dès qu’un
appareil ou émulateur ADB ARM64 en ligne est disponible.

APK vérifié hors dépôt : `~/iav-build/android/reborn-arm64.apk`,
SHA-256 `d03c22d28624eb446d1fc3445616ec4761f4d6adf65e7c0ba8ba8c0dc3235486`.
Rapport statique et journal du smoke test :
`~/iav-build/android/verification/android-verification-20261226T201316Z-3440609.txt`
et `~/iav-build/android/verification/android-logcat-20261226T201316Z-3440609.log`.
Ces fichiers n’ont pas été ajoutés au dépôt.

## Commandes et contrôles

- `./dev agent status` : branche `agent/android-reel`.
- `./dev agent conflicts --mine` : 0 chemin partagé.
- `adb devices -l` : uniquement un transport TCP à l’état `offline`.
- `bash packaging/android/build.sh --verify` : réussite de l’alignement,
  signature APK v2/v3, package et lanceur, contenu ZIP, DEX, ELF AArch64 et
  exports JNI ; `device-test.sh` a signalé « no online Android device » et
  conservé le rapport hors dépôt.
- `./dev agent check` : réussi, dont les tests Rust et 52 tests Python.
  Des avertissements Clippy préexistants subsistent.

## Limites et reprise

Prérequis manquant : un émulateur ARM64 démarré ou un appareil ARM64 Android
8/API 26+ connecté, autorisé pour le débogage USB/TCP et affiché par ADB à
l’état `device`. S’il y a plusieurs cibles en ligne, définir
`REBORN_ANDROID_DEVICE`. Sur cette cible, relancer
`bash packaging/android/build.sh --verify` pour installer l’APK et vérifier
le maintien du Launcher pendant cinq secondes ; cette automatisation ne teste
pas l’import ou le rendu. Sélectionner ensuite dans l’application un APK
complet possédé pour importer le cache, ouvrir le village, et vérifier
manuellement le premier rendu et les logs, comme indiqué dans
[`docs/android.md`](../android.md).

L’état hors ligne ne fournit aucune preuve sur l’installation, JNI, le
fournisseur de documents, l’import, le GPU, les interactions tactiles, l’audio,
la mémoire, la sauvegarde ou la reprise après interruption sur matériel.
