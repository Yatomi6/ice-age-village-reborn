# L1 — Packaging Linux et installation sur nouvelle machine

- **Base** : `dfb5520` (`agent/packaging-linux`)
- **Périmètre** : `packaging/linux/`, `docs/linux.md`,
  `docs/progress/packaging-linux.md`
- **Résultat** :
  - `packaging/linux/package.sh` : résolution de la racine du dépôt (fonctionne
    depuis n'importe quel répertoire), modes `appimage` (défaut), `arch` et
    `tar` (archive portable `Reborn-<version>-x86_64.tar.gz`), option
    `--dry-run` et `--help`, contrôle des prérequis et message clair sur une
    architecture non x86_64. L'AppRun utilise `APPDIR` avec repli sur le
    dossier du script.
  - `packaging/linux/PKGBUILD` : dépendances complétées (`libxrandr`,
    `libxcursor`, chargées par le client).
  - `packaging/linux/reborn.desktop` : `Comment`, `Keywords` et
    `StartupWMClass` ajoutés ; validation `desktop-file-validate`.
  - `packaging/linux/reborn.svg` : SVG valide conservé tel quel.
  - `docs/linux.md` : parcours complet pour une nouvelle machine (prérequis
    Arch/Ubuntu, clonage, compilation, import manuel depuis un APK possédé,
    lancement et variables d'environnement, paquets/archive, limites).
- **Décisions** : l'import reste documenté avec les scripts existants, car
  l'importateur automatique I2 n'est pas encore intégré. Le mode `tar` donne
  un livrable lançable sans FUSE ni `makepkg`. Aucun asset ni code Rust touché.
- **Vérifications** :
  - `bash -n packaging/linux/package.sh`, `desktop-file-validate`,
    parsing XML/SVG.
  - `--dry-run` des trois modes, depuis la racine et depuis `/tmp` ; argument
    inconnu rejeté (code 2).
  - `./dev package tar` produit `dist/Reborn-0.2.0-x86_64.tar.gz` (binaire,
    `reborn.desktop`, `reborn.svg`, `PKGBUILD`) ; `./dev package arch` produit
    `dist/reborn-app-0.2.0-1-x86_64.pkg.tar.zst` avec les mêmes fichiers sous
    `usr/`.
  - `./dev agent check` : garde Git, liens Markdown, build, tests Rust, Clippy
    et 36 tests Python passent (avertissements Clippy préexistants).
- **Limites** : l'AppImage n'a pas été construite localement (outils téléchargés
  par `tools/infra/bootstrap.sh`, réseau non sollicité ici). Le paquet Arch
  n'a pas été installé sur le système. L'import des assets n'est pas encore
  une commande unique (I2). Aucune signature de paquet.
