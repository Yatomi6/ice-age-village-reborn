<p align="center">
  <img src="images/readme-banner-3c4e67.jpg" alt="Ice Age Village: Reborn — bannière" width="100%">
</p>

<p align="center">
  <a href="https://github.com/Yatomi6/ice-age-village-reborn/actions/workflows/linux.yml"><img src="https://github.com/Yatomi6/ice-age-village-reborn/actions/workflows/linux.yml/badge.svg" alt="CI Linux"></a>
  <img src="https://img.shields.io/badge/langage-Rust-orange.svg" alt="Rust">
  <img src="https://img.shields.io/badge/cible-Linux%20%7C%20Android-blue.svg" alt="Linux | Android">
  <img src="https://img.shields.io/badge/statut-en%20développement-yellow.svg" alt="Statut">
  <img src="https://img.shields.io/badge/assets-hors%20dépôt-lightgrey.svg" alt="Assets hors dépôt">
</p>

**Ice Age Village: Reborn** est une réimplémentation **1:1 open source en Rust** du jeu mobile *Ice Age Village* (Gameloft, 2012) : mêmes visuels, mêmes sons, mêmes polices, mêmes chiffres, mêmes comportements et mêmes sauvegardes que l'original.

L'objectif : une application **Linux** puis un **APK Android**, alimentés par les assets du jeu original chargés **à l'exécution depuis l'APK possédé par le joueur**. Aucun asset propriétaire n'est présent dans ce dépôt.

<p align="center">
  <a href="#-démarrage-rapide"><b>Démarrage rapide</b></a> ·
  <a href="#-ce-qui-fonctionne-aujourdhui"><b>État du projet</b></a> ·
  <a href="#-état-visuel-actuel"><b>État visuel</b></a> ·
  <a href="#-contribuer"><b>Contribuer</b></a> ·
  <a href="ROADMAP.md"><b>Roadmap</b></a> ·
  <a href="docs/ARCHITECTURE.md"><b>Architecture</b></a>
</p>

---

## ✨ Le projet en bref

| | |
|---|---|
| 🎯 **Fidélité 1:1** | Comportements, chiffres, textes, sons et visuels identiques à l'original |
| 🦀 **Rust** | Workspace sans dépendance au rendu dans le cœur du jeu |
| 🖥️ **Cibles** | 1) Application Linux · 2) APK Android |
| 🎨 **Assets** | Originaux, chargés depuis un cache local hors dépôt |
| 💾 **Sauvegardes** | Format original `iav_save.bin` lu et écrit à l'identique |
| 🔍 **Méthode** | Rétro-ingénierie documentée et sourcée (`research/`) |
| 🤖 **Développement** | Pensé pour les contributions humaines **et** assistées par agents IA |
| 🌐 **En ligne** | Reporté (amis, visites, classements) |

## 🎮 Ce qui fonctionne aujourd'hui

- **Extraction complète et vérifiée** : 71 archives AuroraX → 741 blobs, 149 textures, 31 tables `21_0xx`, 16 langues, 381 WAV, 146 entrées `.amz` (`tools/verify_extraction.py`).
- **Formats décodés** : AuroraX, BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 »), AMZ, cartes de village, sauvegardes `IceAge*`, audio `.mpc`, tables `21_0xx`.
- **Tables de jeu** : 31/31 tables couvertes par des parseurs ; 27 tables ré-encodées à l'identique (round-trip octet pour octet).
- **Moteur de jeu déterministe (`reborn-core`)** : village, économie, boutique/inventaire, quêtes et dialogues, élevage et familles, collections, succès, événements, mini-jeux, progression/niveaux, audio (temps injecté).
- **Rendu et client (`reborn-render`, `reborn-app`)** : calques, glyphes Unicode, poses BSPRITE, HUD, transitions, export SVG déterministe ; le client affiche l'écran titre, le village isométrique avec textures originales et les panneaux (boutique, quêtes, nurserie, collections, succès, mini-jeux, déblocages), avec scènes R9 (liens, boutons, focus clavier) et sauvegarde/reprise au format original.
- **Import automatique** : la CLI `reborn-import` et l'importeur Android transforment un APK possédé en cache local prêt à jouer.
- **Android** : APK ARM64 `org.reborn.app` (API 26+, `arm64-v8a`, cible 33) construit et vérifié statiquement (alignement ZIP, signature, DEX, exports JNI) ; lanceur avec sélection locale d'un APK possédé et import Rust dans le stockage privé. CI `Android APK`. Le test sur appareil matériel reste à faire (aucun appareil en ligne lors de la dernière tentative).
- **Distribution** : packaging Linux (AppImage, archive `.tar.gz`, `PKGBUILD`) et Android ; le workflow `Release` (tag `v*`) construit et vérifie les paquets puis joint `SHA256SUMS` à la GitHub Release. Aucun tag n'est encore publié ; `workflow_dispatch` construit sans publier.
- **Validation** : référentiel de 11 écrans dans [`docs/validation/`](docs/validation/README.md), harnais de comparaison de captures (`tools/compare_captures.py`) et scénarios (`tools/playthrough_scenarios.py`) ; passes successives V5 → V11, captures conservées localement hors dépôt.
- **CI** : workflows GitHub Actions Linux, `Android APK`, `Release` et comparaison.

Voir [PROGRESS.md](PROGRESS.md) pour le détail et [ROADMAP.md](ROADMAP.md) pour la suite.

## 🖼️ État visuel actuel

Cette section décrit ce qui est **constaté** à l'écran (passe V11 et notes R9/R10b) et ce qui reste en cours. « Fonctionne » ne signifie pas encore « 1:1 vérifié ».

**Conforme ou vérifié**

- Rendu à partir des assets originaux : textures, atlas BSPRITE, sprites et glyphes Unicode ; **0 pixel magenta** sur les 45 captures finales de la passe V11 (1280×720 et 938×522).
- Écran titre localisé, village isométrique avec HUD, et panneaux Boutique, Quêtes, Nurserie, Collections, Succès, Mini-jeux, Déblocages accessibles au **clic réel** et au **clavier**.
- Scènes R9 : boutons dessinés avec la peau UI (`skin.plate`), focus visible (cadre doré) déplaçable avec `F6`/`Maj+F6` et activable avec `Entrée`, liens d'aide fonctionnels.
- Transition de panneau (fondu/glissement) visible à l'ouverture et à la fermeture ; audio actif (flux PipeWire, libellés UI présents dans le manifeste local).
- R10b : libellé du bouton « STUFF » corrigé (`MessageHUD_Tools_Menu`), page Événements sans texte fabriqué.

**En cours / non conforme 1:1**

- **Mise en page d'origine absente** : les écrans R9 sont des écrans de remplacement structurés, pas la mise en page ni tous les champs de l'original ; le bloc UI d'origine n'étant pas décompilé, positions et tailles natives ne sont pas mesurées.
- Menu/pause, options, langue, aide, crédits et contact originaux absents (une aide de remplacement liste des liens).
- VIP, IAP, bonus quotidien et événements partiels ; des identifiants bruts subsistent (`VIP_LEVEL_1`, `XMAS`, `ani_aardvark sprite…`). Statut et nom du village, social absents. Mini-jeux non lançables sur un profil de niveau 1 (verrous 3/30).
- Interactions à corriger : un clic sur le sol vide tente un achat, l'achat n'a pas de confirmation distincte, les boutons de scène ne participent pas au fondu, `Retour` revient toujours au village et le focus persiste après `Échap`.
- Accents limités par le jeu de glyphes ; séparateur de milliers absent ; deux sons d'achat absents du cache local.
- **Comparaison pixel 1:1 non établie** : le harnais H2 est prêt, mais aucune référence originale appariée à résolution égale n'a encore été comparée.

Détail priorisé : [rapport V11](docs/validation/rapport-v11.md). Une refonte 1:1 de l'interface (atlas UI original) est engagée ; un plan de correction est en cours de rédaction.

## 🧱 Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture du workspace Rust" width="100%">
</p>

| Crate | Rôle |
|---|---|
| `crates/reborn-formats` | Parseurs/encodeurs des formats Gameloft (AuroraX, BSPRITE, LANG, XOR32, MPC, AMZ, tables, sauvegardes) |
| `crates/reborn-import` | CLI : extraction de l'APK vers le cache local |
| `crates/reborn-core` | Simulation déterministe, sans rendu (temps injecté, testable) |
| `crates/reborn-render` | Composition graphique, glyphes, HUD, transitions, export SVG |
| `crates/reborn-app` | Client Linux et Android : écrans/scènes, textures, entrées, sauvegarde, audio |
| `research/` | Notes de rétro-ingénierie, sources et inventaires |
| `tools/` | Outils d'analyse/extraction, validation de captures et d'infrastructure |
| `docs/` | Architecture, design, guides de développement, [validation des écrans](docs/validation/README.md), [releases](docs/release.md) |
| `packaging/` | Paquetage Linux (AppImage, archive, PKGBUILD) et Android (APK ARM64) |

## 🚀 Démarrage rapide

### Prérequis

- Rust stable (`mise use rust` ou `rustup toolchain install stable`)
- Un APK **Ice Age Village** que vous possédez légalement (non fourni)
- Linux avec les bibliothèques graphiques usuelles

### Construire et tester

```bash
git clone https://github.com/Yatomi6/ice-age-village-reborn.git
cd ice-age-village-reborn

./dev doctor          # vérifie les prérequis
./dev check           # build + tests + Clippy + vérifications
./dev build           # construit le workspace
```

### Préparer le cache local d'assets

```bash
# Depuis un APK possédé (ou un dossier extrait) vers un cache local hors dépôt
cargo run -p reborn-import -- ~/iav-extracted ~/iav-cache

# Lancer le client avec le cache
./dev run ~/iav-cache
```

Le cache local reste **hors du dépôt** (p. ex. `~/iav-cache/`, gitignoré). Détails : [docs/import.md](docs/import.md).

### Paquets et Android

```bash
./dev package            # AppImage portable Linux (sortie hors dépôt)
./dev android            # APK ARM64 + vérification statique (SDK/NDK requis)
```

Le workflow `Release` reconstruit et vérifie ces paquets sur tag `v*` (AppImage, archive `.tar.gz`, APK ARM64, `SHA256SUMS`). Prérequis et procédures : [docs/release.md](docs/release.md) et [docs/android.md](docs/android.md).

## 🤝 Contribuer

Les contributions sont bienvenues — **humaines ou assistées par agents IA** ! Le projet est organisé pour que plusieurs agents puissent travailler en parallèle sans se marcher dessus.

<p align="center">
  <img src="images/workflow.svg" alt="Flux de contribution multi-agents" width="100%">
</p>

### En 6 étapes

1. **Choisir une tâche** dans [docs/progress/board.md](docs/progress/board.md) ou proposer une nouvelle fiche dans `docs/progress/tasks/`.
2. **Créer son worktree isolé** :
   ```bash
   ./dev agent start <tache>
   ```
3. **Travailler** dans `/home/yatomi/code/perso/ice-age-village-reborn-agents/<tache>`, en suivant [docs/prompts/worker.md](docs/prompts/worker.md) et les règles de [AGENTS.md](AGENTS.md).
4. **Vérifier** localement (garde-fous, liens, build, tests, Clippy, Python) :
   ```bash
   ./dev agent check
   ```
5. **Transmettre** :
   ```bash
   ./dev agent finish        # note de tâche + SHA complet
   ```
6. **Intégration** par le coordinateur :
   ```bash
   ./dev agent integrate <tache> <SHA>
   ./dev check
   ```

### Contribuer avec un agent IA

Le dépôt fournit tout ce qu'il faut pour lancer un agent sur une tâche :

- une **fiche de tâche** (`docs/progress/tasks/*.md`) : périmètre, fichiers autorisés/interdits, critères et tests ;
- un **prompt de travail** standardisé : [docs/prompts/worker.md](docs/prompts/worker.md) ;
- une **aide au lancement** : `bash tools/session.sh <tache>` (FreePi), `npx --yes freebuff@0.2.39`, `copilot`, ou tout autre agent CLI ;
- un **worktree isolé** par tâche via `./dev agent start <tache>` ;
- un **tableau de bord** partagé : `bash tools/session.sh board`.

Exemple de prompt à donner à votre agent :

```text
Tu travailles dans un worktree Git du projet Rust ice-age-village-reborn.
Lis AGENTS.md, docs/prompts/worker.md et docs/progress/tasks/<tache>.md.
Applique uniquement cette tâche, respecte les fichiers autorisés/interdits,
lance ./dev agent check, commite par responsabilité puis ./dev agent finish.
```

### Règles d'or

- ❌ **Aucun asset propriétaire** (textures, sons, polices, tables, APK, sauvegardes) dans Git.
- ❌ **Aucun secret** ni fichier de configuration personnel.
- ✅ **Aucun écrasement** du travail d'un autre agent ; ne jamais réécrire l'historique.
- ✅ **Fichiers partagés protégés** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`.
- ✅ **Une seule session productive à la fois** ; les sous-agents restent en lecture seule.
- ✅ **Avant livraison** : `./dev check` doit passer.

Guide complet : [CONTRIBUTING.md](CONTRIBUTING.md).

## 🗺️ Roadmap

| Étape | État |
|---|---|
| Extraction, formats et tables | ✅ Terminé |
| Moteur de jeu `reborn-core` | ✅ Large couverture (simulation, quêtes, élevage, audio, progression) |
| Rendu `reborn-render` + intégration app | 🟡 Écrans et scènes R9 branchés, mise en page 1:1 non vérifiée |
| Écrans 1:1 et validation comparative | 🚧 Refonte UI 1:1 engagée, harnais prêt, comparaison pixel à faire |
| Build Linux final | 🟡 AppImage, archive et PKGBUILD prêts, workflow Release en place |
| Android | 🟡 APK ARM64 construit et vérifié statiquement, test appareil réel en attente |
| Multijoueur en ligne | ⏸️ Reporté |

Détail complet dans [ROADMAP.md](ROADMAP.md).

## 📚 Documentation

- [Architecture](docs/ARCHITECTURE.md) · [Design du jeu](docs/GAME_DESIGN.md) · [Référence](docs/REFERENCE.md)
- [Développement](docs/developpement.md) · [Infrastructure](docs/infrastructure.md) · [Orchestration multi-agents](docs/orchestration.md)
- [Import APK → cache local](docs/import.md) · [Linux](docs/linux.md) · [Android](docs/android.md) · [Releases](docs/release.md)
- [Validation des écrans](docs/validation/README.md) · [Rapport V11](docs/validation/rapport-v11.md) · [Notes de version](docs/notes-version.md)
- [Guide du joueur](docs/joueur.md) · [FAQ](docs/faq.md) · [Notes de recherche](research/README.md) · [Progression](PROGRESS.md) · [Roadmap](ROADMAP.md)

## ⚖️ Note sur les assets et la propriété intellectuelle

Ce dépôt ne contient **aucun** asset du jeu original (textures, sons, polices, textes, tables, APK, sauvegardes). Le client charge ces fichiers depuis un cache local alimenté par l'APK possédé par l'utilisateur. Le code du remake est indépendant de celui de Gameloft ; *Ice Age Village* et ses éléments associés appartiennent à leurs ayants droit respectifs. Ce projet est un travail de recherche et de préservation à but non lucratif, non affilié à Gameloft.
