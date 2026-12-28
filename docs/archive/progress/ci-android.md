# H5 — Build Android en CI

## Résultat

Ajout du workflow `.github/workflows/android.yml` pour construire les
bibliothèques client et import ARM64 depuis le verrou Cargo, valider le
workspace et la structure/signature de l’APK, puis publier uniquement l’APK
vérifié. Il utilise la chaîne Android fixe déjà utilisée par
`packaging/android/build.sh`. Le build ne dépend pas d’un cache utilisateur ni
d’un APK source ; l’allow-list de `verify.py` rejette les fichiers inattendus.
`docs/android.md` décrit les déclencheurs, contrôles, artefact et limites.

## Commandes et vérifications

- `bash tools/check.sh` — réussi ; build, tests, Clippy et 52 tests Python.
- `./dev agent check` — réussi.
- `bash tools/agent.sh env bash packaging/android/build.sh` — réussi avec le
  SDK local ; signature, alignement, allow-list ZIP, DEX, ABI et exports JNI
  vérifiés. SHA-256 local : `93a2e534648da2f00856204724b43a01a3531e9a65c240f11b77349abc2adcee`.
  L’APK et le rapport ont été écrits hors dépôt.
- Parse YAML Ruby et `git diff --check` — réussis.
- `./dev deps` — réussi en dry-run ; aucune modification du verrou.
- `./dev audit` — échoue sur l’avis existant RUSTSEC-2025-0035 pour
  `macroquad 0.4.16`, sans version corrigée disponible ; licences et sources
  passent.

## Limites

Le workflow GitHub hébergé n’a pas été déclenché depuis ce worktree et aucun
appareil Android n’était connecté. Le smoke test ADB s’est donc ignoré ; seul
le build et la vérification statique du paquet sont validés localement. La clé
debug change à chaque build, donc l’APK CI n’est pas destiné aux mises à jour
signées en production.
