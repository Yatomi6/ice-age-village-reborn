# Ice Age Village: Reborn

Réimplémentation **1:1** du jeu mobile **Ice Age Village** (Gameloft, 2012) : mêmes visuels (assets, polices et sons originaux), même comportement, mêmes chiffres, mêmes sauvegardes.

**Langage cible : Rust.** D'abord une application **Linux** (bureau), puis un **APK Android**.

> 🔒 **Dépôt privé.** Les assets, sons, polices et données extraits de l'APK ne sont **jamais commités** : ils restent dans un cache local alimenté par l'APK possédé par le joueur. Le code du remake est indépendant de celui de Gameloft.

## État actuel

- **Recherche / rétro-ingénierie (Phase 1)** : inventaire APK, format AuroraX décodé (71 archives → 741 blobs hors dépôt), localisation `.LANG` décodée (16 langues, 13 784 entrées), textures BSPRITE/ETC1+alpha décodées (78 PNG + manifeste), documentation des formats.
- **Socle Rust (Phase 0)** : `crates/reborn-formats` amorcé (AuroraX, BSPRITE/ETC1, `.LANG`), pas encore de client.
- L'ancien prototype TypeScript a été **supprimé** (historique conservé dans Git).
- Voir [PROGRESS.md](PROGRESS.md) et [ROADMAP.md](ROADMAP.md).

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
