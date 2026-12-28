# Journal des modifications — Ice Age Village: Reborn

Ce fichier est la version curatée, rédigée à partir des seuls éléments
intégrés au dépôt (crâtes, outils, documentation et CI). Il ne décrit que des
comportements présents dans le code et vérifiés par les commandes citées.

`./dev changelog [base]` génère une liste brute des commits depuis le dernier
tag dans `dist/CHANGELOG.md` (hors Git). Ne pas confondre les deux fichiers.
Le détail de la prochaine release est dans
[docs/notes-version.md](docs/archive/notes-version.md).

## [0.2.0] — release à venir (non publiée)

Aucun tag n'a encore été créé. Les entrées ci-dessous décrivent l'état du
dépôt sur `main` ; la version `0.2.0` est celle des paquets Linux générés par
`packaging/linux/package.sh` (issue de `Cargo.toml`). L'APK Android déclare
`versionName="1.0"` / `versionCode="1"` dans
`packaging/android/AndroidManifest.xml`.

### Étape 0 — purge de l'interface inventée (28 décembre 2026)

- Suppression de tous les modules d'interface non sourcés du client (base UI
  Reborn, HUD, boutique, quêtes, nurserie, collections, succès, déblocages,
  niveau, mini-jeux, tutoriel, VIP, boutique en ligne, textes, menus, scènes,
  transitions) et de leurs outils de contrôle.
- `reborn-render` réduit à ses primitives (composition, glyphes, SVG).
- Le client devient une coquille de diagnostic ; plus aucun écran de jeu
  inventé n'est affiché.
- Création de `UNKNOWNS.md` (registre des éléments non décodés), réécriture de
  README, ROADMAP, PROGRESS, AGENTS, CONTRIBUTING et du tableau de bord par
  parcours ; archives regroupées sous `docs/archive/`.
- Décision : `docs/decisions/2026-12-28-purge-et-reconstruction.md`.

### Ajouté — socle Rust et formats

- Workspace Rust en cinq crates : `reborn-formats` (parseurs et encodeurs),
  `reborn-import` (CLI d'import APK), `reborn-core` (simulation déterministe
  sans rendu), `reborn-render` (composition de scènes et export SVG),
  `reborn-app` (client Linux et Android).
- Formats Gameloft décodés et documentés dans `research/` : AuroraX,
  BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 », clé `0x007FA1E9`), MPC, AMZ, cartes
  de village, sauvegardes `IceAge*` et sérialisation binaire des tables
  `21_0xx`.
- Tables `21_0xx` : parseurs pour les 31 tables et round-trip octet pour octet
  sur les tables couvertes (voir [README.md](README.md)).
- Sauvegardes originales : lecture et réécriture au format `iav_save.bin`
  (XTEA), avec progression locale Reborn dans `<carte>.reborn.json`.

### Ajouté — moteur et client Linux

- `reborn-core` : simulation déterministe (temps injecté) couvrant village,
  économie, boutique et inventaire, quêtes et dialogues, élevage et familles,
  collections, succès, événements datés, mini-jeux, progression/niveaux et
  audio.
- `reborn-render` : calques, glyphes Unicode, poses BSPRITE, HUD, transitions
  et export SVG déterministe.
- `reborn-app` : écran d'accueil, village isométrique, HUD, panneaux boutique,
  quêtes, nurserie, collections, succès, déblocages et mini-jeux ; audio ; mods
  visuels JSON rechargés à chaud (`REBORN_MODS`, `F5`) ; diagnostics `F2`/`F3`/
  `F4` ; journalisation configurable (`REBORN_LOG`, `REBORN_LOG_FILE`).
- Sauvegardes robustes : écriture transactionnelle (`.reborn-preparing`,
  `.reborn-pending`, `.reborn-backup`), verrou de dossier et reprise des
  écritures interrompues.
- Import APK automatique : `reborn-import` produit textures, tables, langues et
  entrées AMZ ; reprise après interruption, refus d'un cache associé à un autre
  APK, entrées `failed` signalées pour les sprites sans texture décodable.
- Outils Python associés : extraction audio et mapping des glyphes
  (`tools/audio_extract.py`, `tools/glyph_mapping.py`), contrôle de complétude
  (`tools/verify_extraction.py`), comparaison de captures et scénarios de
  validation.

### Ajouté — Android

- Paquet `org.reborn.app` (API 26+, ABI `arm64-v8a`, cible 33) : lanceur avec
  sélection locale d'un APK possédé, import Rust dans le stockage privé et
  activité Miniquad qui démarre le client dans le processus `:game`.
- `packaging/android/build.sh --verify` : contrôle de l'alignement ZIP, de la
  signature, du package et de l'activité de lancement, des entrées ZIP
  autorisées, des descripteurs DEX et des exports JNI des deux ELF64 AArch64 ;
  smoke test ADB si un appareil ou un émulateur est en ligne.
- Import sur hôte vérifiable via `packaging/android/test-import.sh` (même
  lecteur ZIP Java et même conversion Rust que sur l'appareil).
- Workflow CI `Android APK` : build et vérification de l'APK, publication du
  seul APK vérifié comme artefact temporaire.

### Ajouté — distribution

- Packaging Linux : AppImage, archive portable `.tar.gz` et paquet Pacman, avec
  sortie hors dépôt (`--out`/`REBORN_DIST`), `--dry-run` et garde-fou Git.
- Workflow `Release` : sur tag `v*`, construit et vérifie les paquets Linux et
  l'APK ARM64, contrôle les listes de fichiers, lance un smoke test de
  l'AppImage sous Xvfb et joint les artefacts plus `SHA256SUMS` à la GitHub
  Release. Un `workflow_dispatch` construit et vérifie sans publier.
- Documentation : guide joueur, FAQ, guides Linux et Android, guide de
  développement, architecture, politique d'assets et guide de release
  ([docs/joueur.md](docs/archive/joueur.md), [docs/faq.md](docs/archive/faq.md),
  [docs/linux.md](docs/linux.md), [docs/android.md](docs/android.md),
  [docs/release.md](docs/release.md)).

### Modifié

- `packaging/linux/reborn.desktop` : `StartupWMClass=miniquad-application`,
  classe réellement annoncée par la fenêtre.
- `packaging/linux/PKGBUILD` : ajout du champ `url`.
- `./dev changelog [base]` produit `dist/CHANGELOG.md` depuis `git log`.

### Limites connues

- Aucun asset propriétaire n'est fourni : sans cache local importé depuis un
  APK possédé, le client n'affiche que l'écran « no textures found ».
- La compatibilité 1:1 n'est pas encore validée écran par écran ; l'état réel
  est suivi dans [PROGRESS.md](PROGRESS.md) et
  [ROADMAP.md](ROADMAP.md).
- L'import APK ne convertit ni les sons `.mpc` en WAV ni le mapping des glyphes
  (`tools/audio_extract.py` et `tools/glyph_mapping.py` restent nécessaires).
- Android : pas de validation sur appareil matériel (import, rendu, tactile,
  audio, sauvegarde) ; la signature est une clé de debug éphémère, différente à
  chaque build, sans clé de distribution configurée.
- Les paquets ne sont pas signés (AppImage et archive) et ne sont pas garantis
  identiques octet par octet.
- Le multijoueur en ligne (amis, visites, classements) est reporté.
- `./dev audit` remonte l'alerte `RUSTSEC-2025-0035` pour `macroquad 0.4.16`,
  sans version corrigée disponible à ce jour.
