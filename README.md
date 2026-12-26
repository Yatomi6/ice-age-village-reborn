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

- **Extraction complète et vérifiée** : 71 archives AuroraX → 741 blobs, 149 textures, 31 tables `21_0xx`, 16 langues, 381 WAV, 146 entrées `.amz`.
- **Formats décodés** : AuroraX, BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 »), AMZ, cartes de village, sauvegardes `IceAge*`, audio `.mpc`.
- **Tables de jeu** : 31/31 tables couvertes par des parseurs ; 27 tables ré-encodées à l'identique (round-trip octet pour octet).
- **Moteur de jeu déterministe (`reborn-core`)** : village, économie, boutique, quêtes et dialogues, élevage, collections, événements, mini-jeux, progression/niveaux, audio.
- **Rendu (`reborn-render`)** : calques, glyphes Unicode, poses BSPRITE, HUD, transitions et export SVG déterministe.
- **Client (`reborn-app`)** : façade de jeu, sauvegarde/reprise au format original, collections et mini-jeux branchés ; finalisation des écrans et intégration audio/progression en cours.
- **Import automatique** : `reborn-import` transforme un APK possédé en cache local prêt à jouer.
- **Packaging** : scripts Linux (`packaging/linux/`) et squelette Android (`packaging/android/`).

Voir [PROGRESS.md](PROGRESS.md) pour le détail et [ROADMAP.md](ROADMAP.md) pour la suite.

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
| `crates/reborn-app` | Client Linux (et base Android) |
| `research/` | Notes de rétro-ingénierie, sources et inventaires |
| `tools/` | Outils d'analyse/extraction et d'infrastructure |
| `docs/` | Architecture, design, guides de développement |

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

## 🤝 Contribuer

Les contributions sont bienvenues — **humaines ou assistées par agents IA** ! Le projet est organisé pour que plusieurs agents puissent travailler en parallèle sans se marcher dessus.

<p align="center">
  <img src="images/workflow.svg" alt="Flux de contribution multi-agents" width="100%">
</p>

### En 5 étapes

1. **Choisir une tâche** dans [docs/progress/board.md](docs/progress/board.md) ou proposer une nouvelle fiche dans `docs/progress/tasks/`.
2. **Créer son worktree isolé** :
   ```bash
   ./dev agent start <tache>
   ```
3. **Travailler** dans `/home/yatomi/code/perso/ice-age-village-reborn-agents/<tache>`, en suivant [docs/prompts/worker.md](docs/prompts/worker.md) et les règles de [AGENTS.md](AGENTS.md).
4. **Vérifier et transmettre** :
   ```bash
   ./dev agent check
   ./dev agent finish        # note de tâche + SHA complet
   ```
5. **Intégration** par le coordinateur :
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
| Rendu `reborn-render` + intégration app | 🚧 En cours |
| Écrans 1:1 et validation comparative | 🚧 En cours |
| Build Linux final | 🚧 Packaging prêt, release à venir |
| Android | 🚧 Squelette prêt, build réel en cours |
| Multijoueur en ligne | ⏸️ Reporté |

Détail complet dans [ROADMAP.md](ROADMAP.md).

## 📚 Documentation

- [Architecture](docs/ARCHITECTURE.md) · [Design du jeu](docs/GAME_DESIGN.md) · [Référence](docs/REFERENCE.md)
- [Développement](docs/developpement.md) · [Infrastructure](docs/infrastructure.md) · [Orchestration multi-agents](docs/orchestration.md)
- [Import APK → cache local](docs/import.md) · [Linux](docs/linux.md) · [Android](docs/android.md)
- [Notes de recherche](research/README.md) · [Progression](PROGRESS.md) · [Roadmap](ROADMAP.md)

## ⚖️ Note sur les assets et la propriété intellectuelle

Ce dépôt ne contient **aucun** asset du jeu original (textures, sons, polices, textes, tables, APK, sauvegardes). Le client charge ces fichiers depuis un cache local alimenté par l'APK possédé par l'utilisateur. Le code du remake est indépendant de celui de Gameloft ; *Ice Age Village* et ses éléments associés appartiennent à leurs ayants droit respectifs. Ce projet est un travail de recherche et de préservation à but non lucratif, non affilié à Gameloft.
