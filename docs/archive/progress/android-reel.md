# P7 — Test Android réel

Branche `agent/android-reel`. Périmètre limité à `packaging/android/**`,
`docs/android.md` et cette note. Aucun changement de script n’était nécessaire :
la vérification APK appelle déjà le smoke test ADB, qui gère explicitement
l’absence d’appareil en ligne, et le script autonome consigne le cas `offline`.

## Résultat

La vérification statique de l’APK a réussi. Le test d’exécution a été ignoré,
car `adb devices -l` ne voyait que `192.168.240.2:5555` à l’état `offline`.
Il n’y a donc eu ni installation, ni lancement Android, ni import du cache
privé, ni affichage du village. Le script est prêt à être relancé dès qu’un
appareil ou émulateur ADB ARM64 autorisé apparaît à l’état `device`.

APK vérifié hors dépôt : `~/iav-build/android/reborn-arm64.apk`,
SHA-256 `d03c22d28624eb446d1fc3445616ec4761f4d6adf65e7c0ba8ba8c0dc3235486`.
Les rapports du dernier essai sont
`~/iav-build/android/verification/android-verification-20261226T201821Z-3490646.txt`
et `~/iav-build/android/verification/android-verification-20261226T201829Z-3491377.txt`.
Les journaux logcat correspondants restent également hors dépôt.

## Commandes et contrôles

- `git status -sb` : branche `agent/android-reel`, arbre propre avant les
  modifications de documentation.
- `./dev agent conflicts --mine` : 0 chemin partagé.
- `adb devices -l` : un transport `192.168.240.2:5555`, état `offline`.
- `bash tools/agent.sh env bash packaging/android/build.sh --verify` :
  réussite de l’alignement, de la signature v2/v3, du package et lanceur,
  contenu ZIP, DEX, ELF AArch64 et exports JNI ; smoke test ignoré faute de
  cible en ligne.
- `bash tools/agent.sh env bash packaging/android/device-test.sh "$HOME/iav-build/android/reborn-arm64.apk"` :
  script autonome exécuté avec succès, smoke test ignoré faute de cible en
  ligne ; rapport produit hors dépôt.
- `./dev agent check` : réussi, tests Rust et 52 tests Python inclus. Des
  avertissements Clippy préexistants subsistent.
- `git diff --check` : réussi.

## Limites et reprise

Prérequis manquant : un émulateur ARM64 démarré ou un appareil ARM64 sous
Android 8/API 26+ connecté, débogage activé, hôte ADB autorisé et cible
affichée à l’état `device` (pas `offline`). Si plusieurs cibles sont en ligne,
définir `REBORN_ANDROID_DEVICE`. Relancer
`bash packaging/android/build.sh --verify` pour installer l’APK et vérifier
le maintien du Launcher pendant cinq secondes ; cette automatisation ne teste
pas l’import ou le rendu. Il faut aussi un APK complet possédé et accessible
au sélecteur Android pour tenter l’import interactif. Ensuite, sélectionner
cet APK, ouvrir le village et vérifier manuellement le premier rendu et les
logs, comme indiqué dans [`docs/android.md`](../../android.md).

L’état actuel ne fournit aucune preuve sur l’installation, JNI, le fournisseur
de documents, l’import, le GPU, les interactions tactiles, l’audio, la mémoire,
la sauvegarde ou la reprise après interruption sur matériel.
