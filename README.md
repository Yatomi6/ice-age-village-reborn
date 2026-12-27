<p align="center">
  <img src="images/etat-projet.svg" alt="Ice Age Village: Reborn — où en est le projet au 27 décembre 2026" width="100%">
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
  <a href="#-où-en-est-le-11-ui"><b>Où en est le 1:1 UI</b></a> ·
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
| 🔍 **Méthode** | Rétro-ingénierie Ghidra documentée et sourcée (`research/`), réimplémentation panneau par panneau |
| 🤖 **Développement** | Pensé pour les contributions humaines **et** assistées par agents IA |
| 🌐 **En ligne** | Reporté (amis, visites, classements) |

## 🎮 Ce qui fonctionne aujourd'hui

- **Extraction complète et vérifiée** : 71 archives AuroraX → 741 blobs, 149 textures, 31 tables `21_0xx`, 16 langues, 381 WAV, 146 entrées `.amz` (`tools/verify_extraction.py`).
- **Formats décodés** : AuroraX, BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 »), AMZ, cartes de village, sauvegardes `IceAge*`, audio `.mpc`, tables `21_0xx`.
- **Tables de jeu** : 31/31 tables couvertes par des parseurs ; 27 tables ré-encodées à l'identique (round-trip octet pour octet).
- **Moteur de jeu déterministe (`reborn-core`)** : village, économie, boutique/inventaire, quêtes et dialogues, élevage et familles, collections, succès, événements, mini-jeux, progression/niveaux, audio (temps injecté).
- **Rendu et client (`reborn-render`, `reborn-app`)** : calques, glyphes Unicode, poses BSPRITE, HUD, transitions, export SVG déterministe ; le client affiche l'écran titre, le village isométrique avec textures originales et les panneaux (boutique, quêtes, nurserie, collections, succès, mini-jeux, déblocages), avec scènes R9 et sauvegarde/reprise au format original.
- **HUD 1:1 décodé** : les fonctions du HUD original (`P=0`) ont été décodées avec Ghidra (C19 : `research/63-hud-code.md`) puis intégrées au client (C20) : ombre des textes, nom tronqué à 7 unités, barre XP découpée avec pourcentage, clés `GOALS`/`STUFF`, cinq actions avec zones cliquables décodées.
- **Carte des 116 panneaux UI** (C21 : `research/64-ui-panneaux.md`) : dispatcher, ouvreur `FUN_00497640`, fermeur `FUN_004bcc38`, rôles, clés `.LANG`, callbacks et priorité de décodage.
- **Socle UI 1:1** (C22 : `research/65-ui-socle.md`) : module HUD dédié `ui_hud.rs` et conventions « un panneau = un module ».
- **Import automatique** : la CLI `reborn-import` et l'importeur Android transforment un APK possédé en cache local prêt à jouer.
- **Android** : APK ARM64 `org.reborn.app` (API 26+, `arm64-v8a`, cible 33) construit et vérifié statiquement ; CI `Android APK`. Le test sur appareil matériel reste à faire.
- **Distribution** : packaging Linux (AppImage, archive `.tar.gz`, `PKGBUILD`) et Android ; workflow `Release` (tag `v*`). Aucun tag n'est encore publié.
- **Validation** : référentiel de 11 écrans dans [`docs/validation/`](docs/validation/README.md), harnais de comparaison de captures (`tools/compare_captures.py`) et scénarios (`tools/playthrough_scenarios.py`) ; captures conservées localement hors dépôt.
- **CI** : workflows GitHub Actions Linux, `Android APK`, `Release` et comparaison.

Voir [PROGRESS.md](PROGRESS.md) pour le détail et [ROADMAP.md](ROADMAP.md) pour la suite.

## 🎯 Où en est le 1:1 UI

La stratégie du 27 décembre 2026 remplace la refonte « UI Reborn » comme source de vérité : l'interface est **réimplémentée 1:1 à partir des fonctions décodées avec Ghidra**, panneau par panneau. La base UI Reborn actuelle reste une base temporaire, remplacée écran par écran.

| Étape | État |
|---|---|
| HUD `P=0` : décodage Ghidra (C19) puis intégration (C20) | ✅ Terminé |
| Carte des 116 panneaux UI (C21, `research/64-ui-panneaux.md`) | ✅ Intégrée |
| Socle UI 1:1 : inventaire, conventions, module `ui_hud.rs` (C22, `research/65-ui-socle.md`) | ✅ Intégrée |
| Dossier Ghidra du premier panneau non-HUD : **P=12 Menu/pause** (C23, `research/66-panneau-ui.md`) | 🚧 En cours (FreePi) |
| Implémentation Rust de P=12 (C24) | ⏳ Prête, après C23 |
| Modules dédiés Succès / Déblocages / complétion (C25, sans Ghidra) | 🚧 En cours (FreeBuff) |

Ordre des panneaux fixé par la carte C21 : **P=12 Menu/pause**, puis **P=13 Boutique**, **P=30 Collections**, **P=19 Élevage/Nurserie**.

**Ce qui reste approximatif dans le client actuel** : les écrans autres que le HUD sont encore la base UI Reborn (mise en page de remplacement, pas la mise en page native) ; menu/pause, options, aide, crédits et contact d'origine manquent ; VIP, IAP, bonus quotidien et événements sont partiels ; statut/nom du village, social et carte du monde absents ; comparaison pixel 1:1 avec l'original non établie.

**Captures** : les captures du jeu (original et client) contiennent des assets propriétaires et restent **hors du dépôt public**, dans `~/iav-reverse/`, `~/tmp/c20/`, `~/tmp/c22/`, etc. L'image ci-dessus est un état du projet généré par nos soins (SVG dans `images/etat-projet.svg`), sans asset du jeu ni image générée par IA.

Détail priorisé : [rapport V11](docs/validation/rapport-v11.md) (archive) et [ROADMAP.md](ROADMAP.md) (stratégie courante).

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
# ou le binaire release, depuis n'importe quel dossier
./target/release/reborn-app ~/iav-cache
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
- ✅ **Ghidra exclusif** : un seul agent ouvre Ghidra à la fois, toujours sur une copie privée ; les sous-agents restent en lecture seule.
- ✅ **UI 1:1** : « un panneau = un module » et constantes sourcées avec adresse Ghidra et confiance (voir `research/65-ui-socle.md`).
- ✅ **Avant livraison** : `./dev check` doit passer.

Guide complet : [CONTRIBUTING.md](CONTRIBUTING.md).

## 🗺️ Roadmap

| Étape | État |
|---|---|
| Extraction, formats et tables | ✅ Terminé |
| Moteur de jeu `reborn-core` | ✅ Large couverture (simulation, quêtes, élevage, audio, progression) |
| Rendu `reborn-render` + intégration app | 🟡 Écrans et scènes R9 branchés, base UI Reborn temporaire |
| UI 1:1 par fonctions décodées (Ghidra) | 🚧 HUD décodé et intégré (C19/C20), carte des 116 panneaux (C21), socle (C22) ; dossier P=12 en cours (C23) |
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
