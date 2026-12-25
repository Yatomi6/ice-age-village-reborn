# Instructions permanentes pour agents IA

## Mission
Faire de **Ice Age Village: Reborn** une réimplémentation indépendante, fidèle et extensible d'Ice Age Village, à partir d'une rétro-ingénierie documentée.

## Règles absolues
1. **Jamais** de copier du code Gameloft, des assets graphiques/sonores, des textes ou des fichiers de sauvegarde propriétaires dans `game/`, `content/`, `assets/` ou le dépôt Git.
2. Les APK, assets extraits et sauvegardes restent **hors du dépôt** (ex. `~/apks`, `~/iav-extracted`, `/tmp/...`). Vérifier `.gitignore`.
3. Toute valeur de gameplay reprise de l'original doit être notée avec sa provenance et son niveau de confiance (wiki, extraction, test).
4. Ne pas déployer de service payant ni d'API payante sans autorisation de l'utilisateur.
5. Le contenu doit rester **data-driven** : ajouter un animal/habitat/quête = éditer `content/*.json` (ou un mod), pas le moteur.

## Structure du dépôt
- `game/` — implémentation Vite + TypeScript + Phaser 3 (cœur pur dans `game/src/core`, rendu dans `game/src/game`, UI dans `game/src/ui`).
- `content/` — JSON de contenu servis dynamiquement (`index.json` + fichiers), validés par `tools/validate_content.mjs`.
- `research/` — notes de rétro-ingénierie, sources, inventaires JSON.
- `tools/` — scripts Python/Node d'analyse, extraction, validation.
- `assets/` — uniquement des ressources créées pour le projet ou libres.
- `server/` — futur backend multijoueur (vide pour l'instant).
- `docs/` — architecture, design, feuille de route.

## Commandes utiles
```bash
cd game
npm install
npm run dev        # serveur local
npm test           # vitest (moteur + contenu)
npm run build      # typecheck + build
node ../tools/validate_content.mjs ../content
python3 ../tools/apk_inventory.py <apk>
python3 ../tools/scan_assets.py <assets_dir>
python3 ../tools/aurora_extract.py <assets_dir> <out_dir>
```

## Conventions techniques
- TypeScript strict, pas de dépendance au DOM dans `game/src/core`.
- Le temps est injecté (`nowFn`) dans le moteur pour des tests déterministes.
- Toute évolution de `GameState` incrémente `SAVE_VERSION` et ajoute une migration dans `MIGRATIONS` (`game/src/core/engine.ts`).
- Tout nouveau type de contenu/objectif/forme d'animal est ajouté au validateur ET aux données.
- Événements moteur → présentation via `engine.events` ; scène ↔ UI via `worldBus`.

## Méthode de travail
- Mettre à jour `PROGRESS.md` après chaque étape significative.
- Documenter toute découverte de format dans `research/`.
- Vérifier le résultat utilisateur (tests, build, capture navigateur) avant de déclarer terminé.
