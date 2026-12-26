# L4 — Release Linux vérifiée et installation machine vierge

- **Base** : branche `agent/release-linux` (worktree
  `ice-age-village-reborn-agents/release-linux`).
- **Périmètre** : `packaging/linux/**`, `docs/linux.md`,
  `docs/progress/release-linux.md`.
- **Résultat** :
  - `packaging/linux/package.sh` :
    - option `--out DIR` (ou `REBORN_DIST=DIR`) pour écrire les artefacts hors
      du dépôt ; un `--out` relatif est résolu depuis le répertoire d'appel ;
    - garde-fou : refuse de produire un artefact dans une zone non ignorée par
      Git (`git check-ignore`), sauf dans `dist/` (déjà ignoré) ;
    - `--dry-run` affiche le chemin exact de l'artefact et vérifie les
      prérequis du mode demandé (dont `curl`/`sha256sum` pour AppImage) ;
    - après construction : contrôle de la présence de l'artefact, affichage du
      `sha256sum` et du chemin final.
  - `packaging/linux/reborn.desktop` : `StartupWMClass=miniquad-application`
    (classe réelle de la fenêtre constatée via `hyprctl clients`, au lieu de
    `reborn-app` qui ne correspondait à aucune fenêtre).
  - `packaging/linux/PKGBUILD` : ajout de `url` (champ vide auparavant).
  - `docs/linux.md` : section 5 réécrite avec les commandes exactes et
    reproductibles (construction hors dépôt, contrôle du contenu, AppImage,
    paquet Arch, archive portable, recette de vérification en environnement
    propre, lancement réel avec cache local) et limites mises à jour.
- **Décisions** :
  - La sortie reste dans `dist/` par défaut pour compatibilité avec `./dev
    package` et la doc existante ; `--out`/`REBORN_DIST` permet une sortie
    hors dépôt sans changer le comportement par défaut.
  - `StartupWMClass` reflète la classe réellement annoncée par miniquad
    (`miniquad-application`), utile au regroupement des fenêtres par le
    compositeur.
- **Vérifications exécutées** :
  - Build release : `bash tools/agent.sh env cargo build --locked --release -p reborn-app`
    (OK).
  - `--dry-run` des 3 modes, depuis la racine et depuis `/tmp` avec `--out`
    relatif (OK) ; sortie dans `packaging/linux` refusée (code 1) ; argument
    inconnu rejeté (code 2) ; `bash -n`, `desktop-file-validate`, parsing SVG
    (OK).
  - Construction des 3 artefacts dans `/tmp/iav-rel-dist` via `--out`
    (hors dépôt) : `Reborn-0.2.0-x86_64.tar.gz`,
    `reborn-app-0.2.0-1-x86_64.pkg.tar.zst`,
    `Reborn-0.2.0-x86_64.AppImage`, avec `sha256sum` affiché. Les outils
    AppImage (`appimagetool`, `runtime`) ont été téléchargés et vérifiés par
    `tools/infra/bootstrap.sh`.
  - Contenu contrôlé : tar = `reborn-app` (755), `reborn.desktop`,
    `reborn.svg`, `PKGBUILD` ; paquet Arch = `.PKGINFO` (dépendances, `url`),
    `usr/bin/reborn-app` (755), `usr/share/applications/reborn.desktop`,
    `usr/share/icons/hicolor/scalable/apps/reborn.svg` (644) ; AppImage =
    `AppRun`, `reborn-app`, `reborn.desktop` (avec `X-AppImage-Version`),
    `reborn.svg` ; `ldd` sans bibliothèque manquante.
  - Environnement propre (dossier temporaire, `HOME` isolé, sans cache) :
    les 3 artefacts restent ouverts au bout de 10 s (code `timeout` 124,
    écran « no textures found »), aucune sortie d'erreur, aucun fichier créé
    dans le `HOME` isolé. AppImage lancée avec FUSE et avec
    `APPIMAGE_EXTRACT_AND_RUN=1`. Fenêtre `miniquad-application` (« Ice Age
    Village: Reborn — atlas viewer ») observée via `hyprctl clients` pour le
    binaire et l'AppImage.
  - Lancement réel : binaire de l'archive tar avec le cache local
    `/home/yatomi/iav-cache`, `REBORN_EXTRACTED` en lecture seule et
    `REBORN_SAVE`/journal dans `/tmp` isolé ; journal de démarrage complet
    (`world: 759 objects`, `game session loaded: 759 objects, level 1`,
    `ui font 1_000`, `audio: 381 sons`), client toujours ouvert après 12 s.
  - `bash tools/agent.sh env ./dev agent check` : voir résultat ci-dessous.
- **Limites (non testées)** :
  - `sudo pacman -U` sur un système réel : non exécuté (droits root et
    modification du système hors périmètre). `pacman --root` en utilisateur
    simple refuse (« you cannot perform this operation unless you are root »).
    Substitution : extraction du `.pkg.tar.zst` dans une racine factice,
    contrôle des permissions et lancement du binaire extrait.
  - Pas de test sur une seconde machine physiquement vierge ni sur une
    distribution Ubuntu/Debian (glibc plus ancienne possible).
  - Pas de validation visuelle complète des écrans avec un cache réel
    (seuls la fenêtre et le journal de démarrage ont été vérifiés).
  - Paquets non signés, aucune publication ni release automatique.
  - L'écran « no textures found » reste le comportement attendu sans cache
    local importé depuis un APK possédé.
