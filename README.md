# Ice Age Village: Reborn

Reconstruction indépendante et extensible du jeu mobile **Ice Age Village** (Gameloft, 2012-2026), avec pour objectif long terme une fidélité 1:1 aux mécaniques et contenus, puis des extensions.

Pile actuelle : **TypeScript strict + Phaser 3 + Vite**, UI DOM/CSS, contenu 100 % JSON externe, sauvegarde versionnée avec migrations, tests Vitest.

## État rapide (voir [PROGRESS.md](PROGRESS.md))

- **Phase 1 (recherche / rétro-ingénierie)** : inventaire APK, format AuroraX décodé (71 archives → 741 blobs hors dépôt), localisation `.LANG` extraite (16 langues, 13 784 entrées), textures BSPRITE/ETC1 décodées (78 PNG hors dépôt via `tools/bsprite_extract.py`), documentation des formats et sources communautaires.
- **Phase 2 (reconstruction)** : tranche verticale jouable — carte, habitats, animaux, économie, élevage, quêtes, niveaux, sauvegarde/hors ligne.
- **Phase 3 (architecture)** : contenu dans `content/*.json` chargé dynamiquement, validation, mods possibles, IDs uniques, migrations de sauvegarde.

## Organisation

```
game/         nouvelle implémentation (projet Vite/Phaser)
research/     résultats de la rétro-ingénierie et sources
tools/        scripts d'analyse, d'extraction et de validation
content/      définitions de contenu JSON (chargées dynamiquement)
assets/       ressources autorisées du remake (aucune ressource propriétaire)
tests/        tests transverses (voir aussi game/tests)
docs/         architecture, conception, feuille de route
server/       future infrastructure multijoueur (non implémentée)
README.md · ROADMAP.md · PROGRESS.md · AGENTS.md · .gitignore
```

## Lancer le jeu

```bash
cd game
npm install
npm run dev          # http://127.0.0.1:5173
npm test             # tests moteur + validation du contenu
npm run build        # typecheck + build production
node ../tools/validate_content.mjs ../content
```

Le contenu (fichiers de `content/`) est servi dynamiquement à la racine du site (Vite `publicDir`) et chargé via `fetch('/index.json')`. Pour ajouter un animal, un habitat ou une quête : modifier `content/*.json`, sans toucher au moteur.

## Règles de travail

- Aucun APK, asset, sauvegarde ou donnée propriétaire dans le dépôt (voir `.gitignore`).
- Le code reste indépendant du code Gameloft ; la recherche sert à comprendre les règles et les formats.
- Voir [AGENTS.md](AGENTS.md) pour les instructions destinées aux agents IA.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- [docs/GAME_DESIGN.md](docs/GAME_DESIGN.md)
- [research/README.md](research/README.md)
- [ROADMAP.md](ROADMAP.md) · [PROGRESS.md](PROGRESS.md)
