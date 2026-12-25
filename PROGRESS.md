# État d'avancement

_Dernière mise à jour : session Phase 1 + restructuration v0.1._

## Ce qui fonctionne réellement

### Moteur (`game/src/core`)
- `GameEngine` pur TypeScript, état sérialisable, contenu injecté (`ContentDB`).
- Contenu chargé dynamiquement depuis `content/*.json` via `loadContentFromUrl`.
- Économie : pièces, glands, XP, production hors ligne plafonnée par habitat.
- Placement sur grille 20×14 (collisions, coûts, déblocage par niveau).
- Animaux : adoption par biome/capacité/niveau.
- Élevage : 2 animaux + minuterie + accélération en glands.
- Quêtes : 9 quêtes chaînées, 6 types d'objectifs, récompenses.
- Sauvegarde versionnée (v2) avec migration automatique depuis v1.
- Validation de contenu à l'exécution et en test.

### Rendu et UI (`game/src/game`, `game/src/ui`)
- Carte Phaser, caméra drag/zoom, placement fantôme valide/invalide.
- Habitats et animaux en textures procédurales, bulles de pièces, barres d'élevage.
- HUD, panneaux Boutique / Quêtes / Habitat, toasts.
- Vérifié dans Chromium headless (placement, adoption, panneaux, aucune erreur console).

### Recherche (`research/`, `tools/`)
- Inventaire APK complet (`research/apk-inventory.json`).
- Classification des 231 chunks d'assets (`research/asset-inventory.json`).
- Extracteur AuroraX opérationnel : 71 archives → 741 blobs (hors dépôt).
- Localisation `.LANG` décodée : 16 langues, 13 784 entrées, catalogue de 325 animaux / 51 habitats / 294 décorations / 1 472 quêtes.
- Textures BSPRITE/ETC1 décodées : `tools/bsprite_extract.py` → 78 PNG RGBA (hors dépôt) avec manifeste (dimensions, en-tête).
- Sources publiques et outils communautaires documentés.

### Tests
- `game/tests/engine.test.ts` : 10 tests moteur + migrations.
- `game/tests/content.test.ts` : 2 tests de validation du contenu.
- `npm run build` : typecheck + build OK.
- `node tools/validate_content.mjs` : contenu valide (7 habitats, 18 animaux, 9 quêtes).

## Ce qui est simulé / provisoire

- Toutes les données de gameplay actuelles sont des valeurs de départ inspirées de l'original, **pas encore les tables exactes** extraites/corrigées.
- Graphismes et absence de sons : volontairement provisoires (aucune ressource propriétaire).
- Pas encore de mini-jeux, collections, Dino World, décorations, événements, amis en ligne.

## Prochains chantiers prioritaires

1. Réassembler les chunks découpés et décoder davantage de ressources.
2. Décrypter XOR32 (paramètres + sauvegardes) avec Ghidra / version antérieure symbolisée.
3. Extraire les tables originales et les importer dans `content/` avec traçabilité.
4. Aligner le moteur sur les règles originales (habitats 4×4, familles, nurserie, etc.).
