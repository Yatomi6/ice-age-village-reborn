# H6 — Release Linux + Android

- **Base** : `agent/ci-release`, base commit
  `b8bd4e21f2194543950ad150ec6dc04fe45a40fb`.
- **Fichiers** : `.github/workflows/release.yml`, `docs/release.md`,
  `docs/progress/ci-release.md`.
- **Résultat** :
  - Le workflow déclenché sur un tag `v*` vérifie le dépôt, construit
    l'AppImage et l'archive Linux, contrôle les listes de fichiers des deux,
    smoke-test l'AppImage sous Xvfb, construit et vérifie l'APK ARM64, puis
    crée les sommes SHA-256. Il publie les paquets uniquement pour les tags ;
    `workflow_dispatch` ne publie pas.
  - Le contenu de l'archive Linux est contrôlé par liste blanche. Le
    vérificateur Android existant rejette les entrées APK inattendues. Les
    constructions utilisent des chemins temporaires hors du dépôt et aucune
    donnée de jeu locale.
  - `docs/release.md` décrit le déclenchement, les artefacts, leur vérification,
    l'absence de ressources propriétaires et les limites des signatures et de
    la reproductibilité octet par octet.
- **Décisions** :
  - Publier l'AppImage et l'archive portable plutôt que dépendre d'un paquet
    Arch produit avec `makepkg` ; publier l'APK ARM64 existant.
  - Isoler le droit `contents: write` dans le job `publish`. Les lancements
    manuels construisent et exposent un artefact Actions temporaire uniquement.
  - La signature Android reste une clé de debug éphémère, sans secret de
    signature de distribution.
- **Vérifications exécutées** :
  - `bash tools/agent.sh env bash tools/check.sh` : OK (code 0).
  - `bash tools/agent.sh env ./dev agent check` : OK (code 0).
  - `git diff --check` : OK.
  - YAML parsé via Ruby `YAML.load_file` ; `actionlint` non installé.
  - `bash tools/agent.sh env ./dev guard` : OK.
  - `bash tools/agent.sh env ./dev deps` : OK, aucune modification du lockfile
    (dry-run ; une mise à jour `proc-macro2` est disponible).
  - `bash tools/agent.sh env ./dev audit` : échec sur l'alerte existante
    `RUSTSEC-2025-0035` pour `macroquad 0.4.16` ; l'audit indique qu'aucune
    version corrigée n'est disponible. Licences et sources passent.
- **Limites** :
  - Le workflow GitHub n'a pas été exécuté dans cette session ; l'APK et les
    paquets Linux n'ont pas été reconstruits localement. La CI doit confirmer
    la chaîne complète avec ses versions de SDK et l'environnement Xvfb.
  - L'alerte `macroquad` reste à traiter dans une tâche de dépendances ; elle
    n'est pas liée aux fichiers modifiés.
