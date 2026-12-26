# Ice Age Village: Reborn

Réimplémentation **1:1** du jeu mobile **Ice Age Village** (Gameloft, 2012) : mêmes visuels (assets, polices et sons originaux), même comportement, mêmes chiffres, mêmes sauvegardes.

**Langage cible : Rust.** D'abord une application **Linux** (bureau), puis un **APK Android**.

> 🔒 **Dépôt privé.** Les assets, sons, polices et données extraits de l'APK ne sont **jamais commités** : ils restent dans un cache local alimenté par l'APK possédé par le joueur. Le code du remake est indépendant de celui de Gameloft.

[Guide de reprise et commandes ./dev](docs/developpement.md) · [Guide de développement Linux et multi-agents](docs/infrastructure.md) · [Consignes de coordination](AGENTS.md)

## État actuel

> **Priorité actuelle : rétro-ingénierie / décompilation pour le 1:1.**
> Le prototype Linux jouable est **mis en pause** (il sert de bac à sable).
> Objectif : chaque comportement observable doit avoir une source vérifiable
> (table `21_0xx`, fonction de `libiceage.so`, capture de l'émulateur).

- **Extraction des assets : terminée et vérifiée** — 71 archives AuroraX → 741 blobs,
  149 textures, 31 tables `21_0xx` (dont `21_010` en clair), 16 langues, 381 WAV,
  146 entrées `.amz` (`tools/verify_extraction.py`).
- **Formats** décodés : AuroraX, BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 »), AMZ,
  cartes de village, sauvegardes `IceAge*`, tables `21_0xx` (schémas partiels),
  audio `.mpc`.
- **Décompilation** : ~25 fonctions de `libiceage.so` (58 090 fonctions) analysées
  dans Ghidra : chargement tables/sauvegardes, mapping entité→sprite, seuils d'XP
  (`21_011`), prérequis de quêtes (`21_003`).
- **Prototype Linux (en pause)** : `reborn-core` / `reborn-app` jouables
  (village, boutique, production, quêtes, collections, audio, sauvegardes).
- L'ancien prototype TypeScript a été **supprimé** (historique conservé dans Git).
- Voir [PROGRESS.md](PROGRESS.md), [ROADMAP.md](ROADMAP.md) et
  [research/18-plan-decompilation-1to1.md](research/18-plan-decompilation-1to1.md).

## Décisions de projet (verrouillées)

| Sujet | Décision |
|---|---|
| Fidélité | 1:1 : visuel, comportement, chiffres, textes, sons, polices identiques à l'original |
| Assets | Originaux de l'APK (jamais recréés), chargés depuis un cache local hors dépôt |
| Langage | Rust |
| Cibles | 1) App Linux, 2) APK Android |
| Audio | Sons originaux (banques `.mpc` décodées) |
| Sauvegardes | Format original (`iav_save.bin`) lu et écrit comme le vrai jeu |
| Polices | Bitmap fonts originales |
| En ligne | Reporté (amis, visites, classements plus tard) |

## Organisation

```
crates/
  reborn-formats/   parseurs des formats Gameloft (AuroraX, BSPRITE/ETC1, LANG, XOR32, MPC, AMZ)
  reborn-import/    CLI : extraction → cache local (atlas PNG, index, tables déchiffrées)
  reborn-core/      (à venir) moteur de jeu déterministe, sans rendu
  reborn-render/    (à venir) rendu et UI
  reborn-app/       (à venir) binaire client Linux
research/           résultats de rétro-ingénierie, sources, inventaires JSON
tools/              scripts d'analyse/extraction (Python, recherche)
docs/               architecture, design, politique d'assets
server/             futur multijoueur (vide, reporté)
```

Le cache local d'assets (APK extrait, textures décodées, sons, tables) vit **hors du dépôt**, p. ex. `~/iav-cache/` (ou `local-assets/`, gitignoré).

## Prérequis (à installer au premier build)

```bash
mise use rust          # ou rustup toolchain install stable
cargo build --workspace
cargo test --workspace
cargo run -p reborn-import -- ~/iav-extracted ~/iav-cache   # cache local d'assets
```

Voir [ROADMAP.md](ROADMAP.md) pour la suite et [AGENTS.md](AGENTS.md) pour les règles de travail.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- [docs/GAME_DESIGN.md](docs/GAME_DESIGN.md)
- [docs/REFERENCE.md](docs/REFERENCE.md)
- [research/README.md](research/README.md)
- [ROADMAP.md](ROADMAP.md) · [PROGRESS.md](PROGRESS.md)


## Note sur les assets

Ce dépôt ne contient aucun asset du jeu original (textures, sons, polices, textes, tables, APK, sauvegardes). Le client charge ces fichiers depuis un cache local alimenté par l'APK possédé par l'utilisateur.
