# Ice Age Village: Reborn

Réimplémentation **1:1 open source en Rust** du jeu mobile *Ice Age Village*
(Gameloft, 2012) : mêmes visuels, sons, polices, textes, chiffres,
comportements et sauvegardes que l'original.

Le dépôt est **public** depuis le 26 décembre 2026 : aucun asset, code, texte
`.LANG`, table ni sauvegarde propriétaire n'y est versionné. Le client charge
les données originales depuis un **cache local hors dépôt** alimenté par l'APK
possédé par l'utilisateur. Cibles : application **Linux**, puis **APK Android**.

## État au 30 décembre 2026

La tranche 1 reste ouverte. Le diagnostic interactif couvre le démarrage,
le village, une partie de la boutique et les deux premiers occupants.
Le dernier essai du propriétaire a relevé [16 écarts](docs/progress/ecarts-tutoriel.md).
La suite du tutoriel et la sauvegarde de ce parcours restent à valider.

**[Reprendre le projet](docs/progress/reprise-tranche-1.md)** ·
[Prompt pour le prochain agent](docs/prompts/relais-tutoriel.md) ·
[Tableau de bord](docs/progress/board.md)

Décision et raisons :
[docs/decisions/2026-12-28-purge-et-reconstruction.md](docs/decisions/2026-12-28-purge-et-reconstruction.md).

### Ce qui a été conservé (sourcé)

| Crate | Rôle | État |
|---|---|---|
| `reborn-formats` | Parseurs/encodeurs des formats Gameloft (AuroraX, BSPRITE/ETC1, `.LANG`, XTEA, AMZ, cartes, tables `21_0xx`, sauvegardes `IceAge*`, polices) | opérationnel |
| `reborn-import` | CLI : APK possédé → cache local hors dépôt | opérationnel |
| `reborn-core` | Simulation déterministe issue des tables (temps injecté, sans rendu) | conservé |
| `reborn-render` | Primitives de composition, glyphes, export SVG | primitives seules (catalogue de scènes et repères HUD retirés) |
| `reborn-app` | Client Linux et parcours de diagnostic | partiel |

Les données extraites de l'APK (741 blobs, 149 textures, 31 tables `21_0xx`,
16 langues, 381 WAV, 146 entrées `.amz`) et les parseurs restent la base de la
reconstruction. Les valeurs dont la provenance reste incertaine sont listées
dans [`UNKNOWNS.md`](UNKNOWNS.md).

### Ce qui a été retiré (inventé ou non prouvé)

Tous les modules d'interface de la base « UI Reborn » et des panneaux non
recettés : HUD, boutique, quêtes, nurserie, collections, succès, déblocages,
niveau, mini-jeux, tutoriel, VIP, boutique en ligne, textes, menus, scènes,
transitions. Voir la décision pour la liste complète et
[`docs/archive/`](docs/archive/README.md) pour les anciennes fiches.

## Méthode : rien d'inventé, tout sourcé

1. **Règle d'or** : chaque texte, image, position, couleur ou constante vient
   d'une fonction décodée (adresse Ghidra), d'une table `21_0xx`, d'une clé
   `.LANG` ou d'un asset de l'APK. Sans preuve, on ne code pas : on inscrit une
   entrée dans [`UNKNOWNS.md`](UNKNOWNS.md).
2. **Tranches verticales** : on suit le parcours du joueur, une tranche à la
   fois — démarrage, première image du village, HUD, interactions du monde,
   puis les panneaux. Voir [`docs/progress/board.md`](docs/progress/board.md).
3. **Preuve visuelle** : une tranche n'est terminée que comparée à l'original
   (captures privées hors dépôt) et essayée par le propriétaire.

Détail de la feuille de route : [`ROADMAP.md`](ROADMAP.md).

## Démarrage rapide

```bash
./dev doctor          # vérifie les prérequis
./dev check           # build + tests + Clippy + garde-fous + liens + Python
./dev build           # construit le workspace
```

Préparer un cache local depuis un APK possédé, puis lancer le client :

```bash
cargo run -p reborn-import -- ~/iav-extracted ~/iav-cache
./dev run ~/iav-cache
```

Le cache et les sauvegardes restent **hors du dépôt** (`~/iav-cache/`,
`~/iav-save/`). Détails : [docs/import.md](docs/import.md),
[docs/linux.md](docs/linux.md).

## Documentation

- [Roadmap](ROADMAP.md) · [Progression](docs/progress/board.md) · [Inconnues](UNKNOWNS.md)
- [Décisions](docs/decisions/2026-12-28-purge-et-reconstruction.md) · [Archives](docs/archive/README.md)
- [Architecture](docs/ARCHITECTURE.md) · [Conception du jeu](docs/GAME_DESIGN.md) · [Référence & assets](docs/REFERENCE.md)
- [Développement](docs/developpement.md) · [Orchestration](docs/orchestration.md) · [Infrastructure](docs/infrastructure.md)
- [Import APK](docs/import.md) · [Linux](docs/linux.md) · [Android](docs/android.md) · [Releases](docs/release.md)
- [Recherche / rétro-ingénierie](research/README.md)

## Contribuer

Lire [`AGENTS.md`](AGENTS.md) et [`docs/prompts/worker.md`](docs/prompts/worker.md).
Les contributions humaines et assistées par agents sont bienvenues, à
condition de respecter la règle d'or et le rythme d'une tranche à la fois.

## Crédits et remerciements

- **GooglyBlox** ([archive.notaspider.dev](https://archive.notaspider.dev)) — pour
  l'archive du **CDN d'Ice Age Village** (les données que le jeu téléchargeait
  depuis les serveurs Gameloft, capturées avant leur fermeture), pour le
  correctif « offline » du jeu, et pour avoir relevé dans `iris-config` la
  liste d'objets du serveur d'août 2015 qui a permis de retrouver les animaux
  d'événement.
- Le **wiki Fandom Ice Age Village** — pour les noms et les images de
  référence des espèces absentes des tables.

## Note sur les assets et la propriété intellectuelle

Ce dépôt ne contient **aucun** asset du jeu original (textures, sons, polices,
textes, tables, APK, sauvegardes). Le client charge ces fichiers depuis un
cache local alimenté par l'APK possédé par l'utilisateur. Le code du remake est
indépendant de celui de Gameloft ; *Ice Age Village* et ses éléments associés
appartiennent à leurs ayants droit respectifs. Ce projet est un travail de
recherche et de préservation à but non lucratif, non affilié à Gameloft.
